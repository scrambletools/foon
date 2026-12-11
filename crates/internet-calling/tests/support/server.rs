//! A mailbox service on this computer, for tests and for trying calls without the real one: call-mailbox's mailboxes behind WebSockets without TLS.

use std::collections::HashMap;
use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use call_mailbox::{
    Effect, FromCaller, FromOwner, Key, LinkId, Mailbox, MailboxId, PING, PONG, Refusal, Route,
    ToCaller, from_text, to_text,
};
use tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tungstenite::http::header::AUTHORIZATION;
use tungstenite::{Message, WebSocket};

/// How long a connection's handshake may take, and how often a connection looks for what to send.
const HANDSHAKE_WAIT: Duration = Duration::from_secs(5);
const TURN: Duration = Duration::from_millis(10);

/// The service, running until dropped.
pub struct Server {
    pub address: SocketAddr,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

/// What every connection shares: the mailboxes, and the switches tests use.
#[derive(Default)]
struct Shared {
    hosted: Mutex<HashMap<MailboxId, Host>>,
    stop: AtomicBool,
    /// Cuts the owner's line once its mailbox has made the next link, before the owner hears of it.
    cut_after_link: AtomicBool,
}

impl Server {
    /// Starts the service at `address`, such as `127.0.0.1:0` for any free port.
    pub fn start(address: &str) -> io::Result<Server> {
        let listener = TcpListener::bind(address)?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let shared = Arc::new(Shared::default());
        let thread = thread::Builder::new()
            .name("mailbox server".into())
            .spawn({
                let shared = shared.clone();
                move || accept(listener, &shared)
            })?;
        Ok(Server {
            address,
            shared,
            thread: Some(thread),
        })
    }

    /// Cuts the owner's line once its mailbox has made the next link, before the owner hears of it.
    pub fn cut_after_link(&self) {
        self.shared.cut_after_link.store(true, Ordering::Relaxed);
    }

    /// Whether the line cut asked for has yet to happen.
    pub fn cut_pending(&self) -> bool {
        self.shared.cut_after_link.load(Ordering::Relaxed)
    }

    /// How many links `mailbox` holds.
    pub fn links_held(&self, mailbox: MailboxId) -> usize {
        lock(&self.shared)
            .get(&mailbox)
            .map_or(0, |host| host.mailbox.stored().links.len())
    }

    /// The service as foon's settings name it.
    pub fn service(&self) -> String {
        format!("http://{}", self.address)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// A mailbox, and the connections of its owner and its caller, each by its number.
struct Host {
    mailbox: Mailbox,
    owner: Option<(u64, Sender<Say>)>,
    caller: Option<(u64, Sender<Say>)>,
}

/// What a connection is told to do by another.
enum Say {
    Text(String),
    Close,
}

#[derive(Clone, Copy)]
enum Role {
    Owner,
    Caller,
}

fn lock(shared: &Shared) -> MutexGuard<'_, HashMap<MailboxId, Host>> {
    shared.hosted.lock().unwrap_or_else(PoisonError::into_inner)
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs())
        .unwrap_or(0)
}

fn new_link() -> LinkId {
    let mut bytes = [0; LinkId::BYTES];
    getrandom::fill(&mut bytes).expect("the system gives random numbers");
    LinkId(bytes)
}

fn accept(listener: TcpListener, shared: &Arc<Shared>) {
    let mut next = 1;
    while !shared.stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let (shared, number) = (shared.clone(), next);
                next += 1;
                let _ = thread::Builder::new()
                    .name("mailbox connection".into())
                    .spawn(move || serve(stream, &shared, number));
            }
            Err(_) => thread::sleep(TURN),
        }
    }
}

fn serve(stream: TcpStream, shared: &Shared, number: u64) {
    if stream.set_nonblocking(false).is_err()
        || stream.set_read_timeout(Some(HANDSHAKE_WAIT)).is_err()
    {
        return;
    }
    let mut path = String::new();
    let mut bearer = None;
    let callback = |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
        path = request.uri().path().to_owned();
        bearer = request
            .headers()
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        Ok(response)
    };
    let Ok(mut socket) = tungstenite::accept_hdr(stream, callback) else {
        return;
    };
    if socket.get_ref().set_read_timeout(Some(TURN)).is_err() {
        return;
    }
    let (sender, said) = mpsc::channel();
    let Some((mailbox, role)) = enter(
        &mut socket,
        shared,
        &path,
        bearer.as_deref(),
        number,
        sender,
    ) else {
        return;
    };
    'serving: while !shared.stop.load(Ordering::Relaxed) {
        while let Ok(say) = said.try_recv() {
            match say {
                Say::Text(text) => {
                    let _ = socket.send(Message::text(text));
                }
                Say::Close => {
                    let _ = socket.close(None);
                    let _ = socket.flush();
                    break 'serving;
                }
            }
        }
        match socket.read() {
            Ok(Message::Text(text)) if text.as_str() == PING => {
                let _ = socket.send(Message::text(PONG));
            }
            Ok(Message::Text(text)) => {
                let mut hosted = lock(shared);
                let Some(host) = hosted.get_mut(&mailbox) else {
                    break;
                };
                let mut cut = false;
                let effects = match role {
                    Role::Owner
                        if host
                            .owner
                            .as_ref()
                            .is_some_and(|(owner, _)| *owner == number) =>
                    {
                        from_text::<FromOwner>(text.as_str()).map(|message| {
                            cut = matches!(message, FromOwner::MakeLink { .. })
                                && shared.cut_after_link.swap(false, Ordering::Relaxed);
                            host.mailbox.from_owner(message, unix_now(), new_link)
                        })
                    }
                    Role::Caller
                        if host
                            .caller
                            .as_ref()
                            .is_some_and(|(caller, _)| *caller == number) =>
                    {
                        from_text::<FromCaller>(text.as_str())
                            .map(|message| host.mailbox.from_caller(message))
                    }
                    _ => None,
                };
                if cut {
                    break;
                }
                apply(host, effects.unwrap_or_default());
            }
            Ok(Message::Close(_)) => {
                let _ = socket.flush();
                break;
            }
            Ok(_) => {}
            Err(tungstenite::Error::Io(error))
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) => {}
            Err(_) => break,
        }
        let _ = socket.flush();
    }
    let mut hosted = lock(shared);
    if let Some(host) = hosted.get_mut(&mailbox) {
        let effects = match role {
            Role::Owner
                if host
                    .owner
                    .as_ref()
                    .is_some_and(|(owner, _)| *owner == number) =>
            {
                host.owner = None;
                host.mailbox.owner_left()
            }
            Role::Caller
                if host
                    .caller
                    .as_ref()
                    .is_some_and(|(caller, _)| *caller == number) =>
            {
                host.caller = None;
                host.mailbox.caller_left()
            }
            _ => Vec::new(),
        };
        apply(host, effects);
    }
}

/// Lets a new connection into its mailbox by its path, or tells it why not and closes it.
fn enter(
    socket: &mut WebSocket<TcpStream>,
    shared: &Shared,
    path: &str,
    bearer: Option<&str>,
    number: u64,
    sender: Sender<Say>,
) -> Option<(MailboxId, Role)> {
    let refused = match Route::of(path) {
        Some(Route::Owner(mailbox)) => {
            let key = bearer.and_then(Key::from_bearer)?;
            let mut hosted = lock(shared);
            let host = hosted.entry(mailbox).or_insert_with(|| Host {
                mailbox: Mailbox::new(&key),
                owner: None,
                caller: None,
            });
            if !host.mailbox.opens_for(&key) {
                let _ = socket.close(None);
                let _ = socket.flush();
                return None;
            }
            if let Some((_, earlier)) = host.owner.replace((number, sender)) {
                let _ = earlier.send(Say::Close);
            }
            host.mailbox.owner_came();
            return Some((mailbox, Role::Owner));
        }
        Some(Route::Caller(mailbox, link)) => {
            let mut hosted = lock(shared);
            match hosted.get_mut(&mailbox) {
                Some(host) => match host.mailbox.knock(link, unix_now()) {
                    Ok(effects) => {
                        host.caller = Some((number, sender));
                        apply(host, effects);
                        return Some((mailbox, Role::Caller));
                    }
                    Err(why) => why,
                },
                None => Refusal::Closed,
            }
        }
        None => {
            let _ = socket.close(None);
            let _ = socket.flush();
            return None;
        }
    };
    let _ = socket.send(Message::text(to_text(&ToCaller::Refused { why: refused })));
    let _ = socket.close(None);
    let _ = socket.flush();
    None
}

fn apply(host: &mut Host, effects: Vec<Effect>) {
    for effect in effects {
        match effect {
            Effect::ToOwner(message) => {
                if let Some((_, owner)) = &host.owner {
                    let _ = owner.send(Say::Text(to_text(&message)));
                }
            }
            Effect::ToCaller(message) => {
                if let Some((_, caller)) = &host.caller {
                    let _ = caller.send(Say::Text(to_text(&message)));
                }
            }
            Effect::CloseCaller => {
                if let Some((_, caller)) = host.caller.take() {
                    let _ = caller.send(Say::Close);
                }
            }
            Effect::Store | Effect::Alarm(_) | Effect::CallerIs(_) => {}
        }
    }
}
