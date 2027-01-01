//! The thread the calls run on: the line to this computer's own mailbox, the line to a mailbox it rings through, and the store.

use std::collections::{HashSet, VecDeque};
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use call_mailbox::{
    CallId, CallLink, CallMessage, FromOwner, Key, Link, LinkId, MailboxId, PING, PONG, Secret,
    ToCaller, ToOwner, from_text, owner_path, to_text,
};
use rustls::ClientConfig;

use crate::calls::{Calls, Out};
use crate::line::{self, Heard, Line, Service};
use crate::peer::{Peer, PeerSaid, Routes, Sending, ToPeer};
use crate::store::{Kept, KeptLink, Store};
use crate::{
    Call, MadeLink, MailboxState, MediaSink, MediaState, Phase, Problem, Routing, Settings,
    Snapshot,
};

/// How often the thread looks at its lines when the app asks nothing.
const TURN: Duration = Duration::from_millis(20);

/// How often the line to this computer's own mailbox is pinged, and how long it may say nothing before it counts as gone.
const PING_EVERY: Duration = Duration::from_secs(30);
const OWNER_SILENT: Duration = Duration::from_secs(75);

/// How long after the line to the own mailbox fails it is tried again, doubling each time up to the most.
const RETRY_FIRST: Duration = Duration::from_secs(1);
const RETRY_MOST: Duration = Duration::from_secs(30);

/// How long a closing line may take to say goodbye.
const CLOSING_WAIT: Duration = Duration::from_secs(2);

/// How long quitting waits for the last messages to go.
const QUIT_WAIT: Duration = Duration::from_millis(500);

/// What the app asks.
pub(crate) enum Input {
    MakeLink(Option<Duration>),
    Withdraw(LinkId),
    Open(CallLink, bool),
    PermitPreview(bool),
    Previews(LinkId, bool),
    Answer(bool),
    Leave,
    Dismiss,
    AskWakeKey,
    WakeBy(Option<String>),
    Woken,
    Quit,
}

/// A line opened, or not, on a thread of its own.
enum Opened {
    Owner(Result<Line, String>),
    Caller(CallId, Result<Line, String>),
}

pub(crate) struct Running {
    service: Service,
    /// The service as the settings give it, which the store keeps mailboxes by.
    service_name: String,
    tls: Option<Arc<ClientConfig>>,
    store_path: PathBuf,
    store: Store,
    calls: Calls,
    shared: Arc<Mutex<Snapshot>>,
    changed: Box<dyn Fn() + Send>,
    began: Instant,
    /// The line to this computer's own mailbox, and how it stands.
    owner: Option<Line>,
    state: MailboxState,
    opening_owner: bool,
    owner_heard: Duration,
    owner_pinged: Duration,
    retry_at: Option<Duration>,
    retry_wait: Duration,
    /// What waits for the own mailbox's line, each link asked for with its secret.
    waiting: Vec<(FromOwner, Option<Secret>)>,
    /// The links asked for on the line, each with its secret, in order, until the mailbox makes them.
    asked: VecDeque<(FromOwner, Secret)>,
    /// The line to the mailbox of a link this computer opened, for that call.
    caller: Option<(CallId, Line)>,
    /// Lines saying goodbye, since when.
    closing: Vec<(Line, Duration)>,
    opened_sender: Sender<Opened>,
    opened: Receiver<Opened>,
    problem: Option<Problem>,
    stun: Vec<String>,
    routing: Routing,
    /// The call's sound and picture, where the app's frames go to them, and where they go to the app.
    peer: Option<(CallId, Peer)>,
    peer_said_sender: Sender<(CallId, PeerSaid)>,
    peer_said: Receiver<(CallId, PeerSaid)>,
    sending: Sending,
    media: MediaSink,
    /// Whether the app wants the key phones are woken with, and the key.
    wants_wake_key: bool,
    wake_key: Option<String>,
    wakes_gone: u32,
    /// The token the mailbox is to wake this phone by, once the app says.
    wake_by: Option<Option<String>>,
}

impl Running {
    pub(crate) fn new(
        settings: Settings,
        shared: Arc<Mutex<Snapshot>>,
        changed: Box<dyn Fn() + Send>,
        sending: Sending,
        media: MediaSink,
    ) -> io::Result<Running> {
        let service = Service::parse(&settings.service).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("not a mailbox service: {:?}", settings.service),
            )
        })?;
        let tls = if service.tls() {
            Some(crate::tls_config().map_err(io::Error::other)?)
        } else {
            None
        };
        let store = Store::load(&settings.store)?;
        let (opened_sender, opened) = mpsc::channel();
        let (peer_said_sender, peer_said) = mpsc::channel();
        Ok(Running {
            service,
            service_name: settings.service,
            tls,
            store_path: settings.store,
            store,
            calls: Calls::new(crate::name_shown(&settings.name)),
            shared,
            changed,
            began: Instant::now(),
            owner: None,
            state: MailboxState::NotMade,
            opening_owner: false,
            owner_heard: Duration::ZERO,
            owner_pinged: Duration::ZERO,
            retry_at: None,
            retry_wait: RETRY_FIRST,
            waiting: Vec::new(),
            asked: VecDeque::new(),
            caller: None,
            closing: Vec::new(),
            opened_sender,
            opened,
            problem: None,
            stun: settings.stun,
            routing: settings.routing,
            peer: None,
            peer_said_sender,
            peer_said,
            sending,
            media,
            wants_wake_key: false,
            wake_key: None,
            wakes_gone: 0,
            wake_by: None,
        })
    }

    pub(crate) fn run(mut self, inputs: Receiver<Input>) {
        self.open_owner();
        self.publish();
        loop {
            let mut next = inputs
                .recv_timeout(TURN)
                .map_err(|error| error == RecvTimeoutError::Disconnected);
            loop {
                match next {
                    Ok(Input::Quit) | Err(true) => {
                        self.quit();
                        return;
                    }
                    Ok(input) => self.take(input),
                    Err(false) => break,
                }
                next = inputs
                    .try_recv()
                    .map_err(|error| error == TryRecvError::Disconnected);
            }
            self.turn();
            self.publish();
        }
    }

    fn now(&self) -> Duration {
        self.began.elapsed()
    }

    fn take(&mut self, input: Input) {
        let now = self.now();
        match input {
            Input::MakeLink(lasts) => self.make_link(lasts),
            Input::Withdraw(link) => self.withdraw(link),
            Input::Open(link, preview) => {
                self.calls
                    .open(link, CallId(u64::from_be_bytes(random())), now);
                self.calls.permit_preview(preview);
            }
            Input::PermitPreview(permit) => self.calls.permit_preview(permit),
            Input::Previews(link, previews) => self.previews(link, previews),
            Input::Answer(accept) => self.calls.answer(accept, now),
            Input::Leave => self.calls.leave(),
            Input::Dismiss => self.calls.dismiss(),
            Input::AskWakeKey => {
                self.wants_wake_key = true;
                self.say_waking(true, false);
            }
            Input::WakeBy(token) => {
                self.wake_by = Some(token);
                self.say_waking(false, true);
            }
            Input::Woken => self.woken(now),
            Input::Quit => {}
        }
        self.carry_out();
    }

    fn turn(&mut self) {
        let now = self.now();
        let unix = unix_now();
        while let Ok(opened) = self.opened.try_recv() {
            self.opened(opened, now, unix);
        }
        self.hear_owner(now, unix);
        self.hear_caller(now, unix);
        while let Ok((call, said)) = self.peer_said.try_recv() {
            match said {
                PeerSaid::Description(sdp) => self.calls.described(call, sdp, unix),
                PeerSaid::Media(state) => self.calls.media_is(call, state),
            }
        }
        self.calls.step(now);
        self.carry_out();
        self.keep_owner(now);
        if let Some((_, line)) = self.caller.as_mut() {
            line::flush(line);
        }
        self.close_lines(now);
        self.expire_links(unix);
    }

    fn kept(&self) -> Option<&Kept> {
        self.store.kept(&self.service_name)
    }

    fn kept_mut(&mut self) -> Option<&mut Kept> {
        self.store.kept_mut(&self.service_name)
    }

    fn save(&self) {
        if let Err(error) = self.store.save(&self.store_path) {
            eprintln!(
                "internet-calling: could not keep the links in {}: {error}",
                self.store_path.display()
            );
        }
    }

    fn make_link(&mut self, lasts: Option<Duration>) {
        if self.kept().is_none() {
            self.store.mailboxes.push(Kept {
                service: self.service_name.clone(),
                mailbox: MailboxId(random()),
                key: Key(random()),
                links: Vec::new(),
            });
            self.save();
            self.open_owner();
        }
        let lasts = lasts.map(|lasts| lasts.as_secs());
        self.tell_owner(FromOwner::MakeLink { lasts }, Some(Secret(random())));
    }

    fn withdraw(&mut self, link: LinkId) {
        if let Some(kept) = self.kept_mut() {
            kept.links.retain(|kept| kept.id != link);
            self.save();
        }
        self.tell_owner(FromOwner::Withdraw { link }, None);
    }

    fn secret_of(&self, link: LinkId) -> Option<Secret> {
        self.kept_link(link).map(|kept| kept.secret)
    }

    fn kept_link(&self, link: LinkId) -> Option<&KeptLink> {
        self.kept()?.links.iter().find(|kept| kept.id == link)
    }

    fn previews(&mut self, link: LinkId, previews: bool) {
        let Some(kept) = self
            .kept_mut()
            .and_then(|kept| kept.links.iter_mut().find(|kept| kept.id == link))
        else {
            return;
        };
        if kept.previews != previews {
            kept.previews = previews;
            self.save();
        }
    }

    /// Says `message` to the own mailbox, or keeps it until its line is up.
    fn tell_owner(&mut self, message: FromOwner, secret: Option<Secret>) {
        let sent = self
            .owner
            .as_mut()
            .map(|owner| line::say(owner, to_text(&message)));
        match sent {
            Some(true) => {
                if let Some(secret) = secret {
                    self.asked.push_back((message, secret));
                }
            }
            Some(false) => {
                let now = self.now();
                self.owner_down(now, "it closed");
                self.waiting.push((message, secret));
            }
            None => self.waiting.push((message, secret)),
        }
    }

    /// Asks for the key to be woken with, and leaves the token, where the app wants it and the line is up; each new line says both again.
    fn say_waking(&mut self, key: bool, token: bool) {
        if self.owner.is_some() && key && self.wants_wake_key {
            self.tell_owner(FromOwner::WakeKey, None);
        }
        if self.owner.is_some()
            && token
            && let Some(token) = self.wake_by.clone()
        {
            self.tell_owner(FromOwner::WakeBy { token }, None);
        }
    }

    fn woken(&mut self, now: Duration) {
        let live = |call: Call| !matches!(call.phase, Phase::Ended(_));
        if self.opening_owner || self.calls.call().is_some_and(live) {
            return;
        }
        if self.owner.is_some() {
            self.owner_down(now, "it may have gone stale");
        }
        self.retry_wait = RETRY_FIRST;
        self.open_owner();
    }

    fn open_owner(&mut self) {
        if self.owner.is_some() || self.opening_owner {
            return;
        }
        let Some(kept) = self.kept() else {
            return;
        };
        let (path, key) = (owner_path(kept.mailbox), kept.key);
        self.opening_owner = true;
        self.retry_at = None;
        if self.state != MailboxState::Down {
            self.state = MailboxState::Connecting;
        }
        let (service, tls, sender) = (
            self.service.clone(),
            self.tls.clone(),
            self.opened_sender.clone(),
        );
        let spawned = std::thread::Builder::new()
            .name("mailbox line".into())
            .spawn(move || {
                let opened = line::open(&service, &path, Some(&key), tls.as_ref());
                let _ = sender.send(Opened::Owner(opened));
            });
        if spawned.is_err() {
            let now = self.now();
            self.owner_down(now, "no thread to open it on");
        }
    }

    fn dial(&mut self, call: CallId, link: CallLink) {
        let (service, tls, sender) = (
            self.service.clone(),
            self.tls.clone(),
            self.opened_sender.clone(),
        );
        let spawned = std::thread::Builder::new()
            .name("call line".into())
            .spawn(move || {
                let opened = line::open(&service, &link.caller_path(), None, tls.as_ref());
                let _ = sender.send(Opened::Caller(call, opened));
            });
        if spawned.is_err() {
            let (now, unix) = (self.now(), unix_now());
            self.calls.dialled(call, false, now, unix);
        }
    }

    fn opened(&mut self, opened: Opened, now: Duration, unix: u64) {
        match opened {
            Opened::Owner(Ok(line)) => {
                eprintln!("internet-calling: connected to this computer's mailbox");
                self.opening_owner = false;
                self.owner = Some(line);
                self.state = MailboxState::Connected;
                self.owner_heard = now;
                self.owner_pinged = now;
                self.retry_wait = RETRY_FIRST;
                self.tell_owner(FromOwner::ListLinks, None);
                self.say_waking(true, true);
                for (message, secret) in std::mem::take(&mut self.waiting) {
                    self.tell_owner(message, secret);
                }
            }
            Opened::Owner(Err(error)) => {
                self.opening_owner = false;
                self.owner_down(now, &error);
            }
            Opened::Caller(call, Ok(mut line)) => {
                if self.calls.wants_line(call) {
                    self.caller = Some((call, line));
                    self.calls.dialled(call, true, now, unix);
                } else {
                    let _ = line.close(None);
                    self.closing.push((line, now));
                }
            }
            Opened::Caller(call, Err(error)) => {
                eprintln!("internet-calling: could not reach the link's mailbox: {error}");
                self.calls.dialled(call, false, now, unix);
            }
        }
    }

    fn owner_down(&mut self, now: Duration, why: &str) {
        eprintln!(
            "internet-calling: this computer's mailbox is out of reach ({why}), trying again in {} s",
            self.retry_wait.as_secs()
        );
        self.owner = None;
        self.opening_owner = false;
        self.state = MailboxState::Down;
        // Asked again once the line is back, and a link made meanwhile is withdrawn then, as this computer has no secret for it.
        let asked = std::mem::take(&mut self.asked);
        self.waiting.splice(
            0..0,
            asked
                .into_iter()
                .map(|(message, secret)| (message, Some(secret))),
        );
        self.retry_at = Some(now + self.retry_wait);
        self.retry_wait = (self.retry_wait * 2).min(RETRY_MOST);
    }

    fn keep_owner(&mut self, now: Duration) {
        let Some(owner) = self.owner.as_mut() else {
            if !self.opening_owner && self.retry_at.is_some_and(|at| now >= at) {
                self.open_owner();
            }
            return;
        };
        let kept = if now.saturating_sub(self.owner_heard) >= OWNER_SILENT {
            false
        } else if now.saturating_sub(self.owner_pinged) >= PING_EVERY {
            self.owner_pinged = now;
            line::say(owner, PING.into())
        } else {
            line::flush(owner)
        };
        if !kept {
            self.owner_down(now, "it went quiet");
        }
    }

    fn hear_owner(&mut self, now: Duration, unix: u64) {
        loop {
            let Some(owner) = self.owner.as_mut() else {
                return;
            };
            match line::hear(owner) {
                Heard::Text(text) => {
                    self.owner_heard = now;
                    if text != PONG
                        && let Some(message) = from_text::<ToOwner>(&text)
                    {
                        self.own_mailbox_said(message, now, unix);
                    }
                }
                Heard::Other => self.owner_heard = now,
                Heard::Nothing => return,
                Heard::Closed => {
                    self.owner_down(now, "it closed");
                    return;
                }
            }
        }
    }

    fn own_mailbox_said(&mut self, message: ToOwner, now: Duration, unix: u64) {
        match message {
            ToOwner::LinkMade { link } => {
                let Some((_, secret)) = self.asked.pop_front() else {
                    return;
                };
                if let Some(kept) = self.kept_mut() {
                    kept.links.push(KeptLink {
                        id: link.id,
                        secret,
                        expires: link.expires,
                        previews: false,
                    });
                    self.save();
                }
                self.problem = None;
            }
            ToOwner::TooManyLinks => {
                self.asked.pop_front();
                self.problem = Some(Problem::TooManyLinks);
            }
            ToOwner::Withdrawn { link } => {
                if let Some(kept) = self.kept_mut() {
                    let before = kept.links.len();
                    kept.links.retain(|kept| kept.id != link);
                    if kept.links.len() != before {
                        self.save();
                    }
                }
            }
            ToOwner::Links { links } => self.reconcile(&links),
            ToOwner::Rung {
                call,
                link,
                name,
                proof,
                preview,
            } => {
                let secret = self.secret_of(link);
                self.calls.rung(call, secret, &name, &proof, now, unix);
                if preview && self.kept_link(link).is_some_and(|kept| kept.previews) {
                    self.calls.ask_preview(call);
                }
            }
            ToOwner::Call { call, message } => {
                self.calls.heard_from_caller(call, message, now, unix);
            }
            ToOwner::CallerLeft { call } => self.calls.caller_left(call),
            ToOwner::Relays { call, relays } => self.calls.give_relays(call, relays),
            ToOwner::WakeKey { key } => self.wake_key = key,
            ToOwner::WakeGone => {
                self.wake_by = None;
                self.wakes_gone += 1;
            }
        }
    }

    /// Keeps only the links the mailbox still has, and withdraws those it has whose secret this computer lost.
    fn reconcile(&mut self, links: &[Link]) {
        let Some(kept) = self.kept_mut() else {
            return;
        };
        let on_service: HashSet<LinkId> = links.iter().map(|link| link.id).collect();
        let before = kept.links.len();
        kept.links.retain(|kept| on_service.contains(&kept.id));
        let known: HashSet<LinkId> = kept.links.iter().map(|kept| kept.id).collect();
        let forgotten = kept.links.len() != before;
        if forgotten {
            self.save();
        }
        for link in on_service.difference(&known) {
            self.tell_owner(FromOwner::Withdraw { link: *link }, None);
        }
    }

    fn hear_caller(&mut self, now: Duration, unix: u64) {
        loop {
            let Some((call, line)) = self.caller.as_mut() else {
                return;
            };
            let call = *call;
            match line::hear(line) {
                Heard::Text(text) => {
                    if let Some(message) = from_text::<ToCaller>(&text) {
                        self.calls.their_mailbox_said(message, now, unix);
                    }
                }
                Heard::Other => {}
                Heard::Nothing => return,
                Heard::Closed => {
                    self.caller = None;
                    self.calls.line_closed(call);
                    return;
                }
            }
        }
    }

    fn carry_out(&mut self) {
        let now = self.now();
        for out in self.calls.drain() {
            match out {
                Out::Owner(message) => {
                    let alive = matches!(
                        message,
                        FromOwner::Call {
                            message: CallMessage::Alive,
                            ..
                        }
                    );
                    if !(alive && self.owner.is_none()) {
                        self.tell_owner(message, None);
                    }
                }
                Out::Dial(call, link) => self.dial(call, link),
                Out::Caller(message) => {
                    if let Some((_, line)) = self.caller.as_mut() {
                        line::say(line, to_text(&message));
                    }
                }
                Out::HangUpLine => {
                    if let Some((_, mut line)) = self.caller.take() {
                        let _ = line.close(None);
                        self.closing.push((line, now));
                    }
                }
                Out::StartPeer(call, offer) => self.start_peer(call, offer),
                Out::PeerAnswer(sdp) => {
                    if let Some((_, peer)) = &self.peer {
                        let _ = peer.input.send(ToPeer::Answer(sdp));
                    }
                }
                Out::StopPeer => self.stop_peer(),
            }
        }
    }

    fn start_peer(&mut self, call: CallId, offer: Option<String>) {
        self.stop_peer();
        let media = self
            .media
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let started = Peer::start(
            call,
            offer,
            Routes {
                stun: self.stun.clone(),
                relays: self.calls.relays_for(call),
                routing: self.routing,
                tls: self.tls.clone(),
            },
            self.peer_said_sender.clone(),
            media,
        );
        match started {
            Ok(peer) => {
                *self
                    .sending
                    .peer
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = Some(peer.input.clone());
                self.peer = Some((call, peer));
            }
            Err(error) => {
                eprintln!(
                    "internet-calling: could not start the call's sound and picture: {error}"
                );
                self.calls.media_is(call, MediaState::Failed);
            }
        }
    }

    fn stop_peer(&mut self) {
        *self
            .sending
            .peer
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = None;
        self.peer = None;
    }

    fn close_lines(&mut self, now: Duration) {
        self.closing
            .retain_mut(|(line, since)| now.saturating_sub(*since) < CLOSING_WAIT && goodbye(line));
    }

    fn expire_links(&mut self, unix: u64) {
        let Some(kept) = self.kept_mut() else {
            return;
        };
        let before = kept.links.len();
        kept.links
            .retain(|kept| kept.expires.is_none_or(|expires| expires > unix));
        if kept.links.len() != before {
            self.save();
        }
    }

    fn publish(&mut self) {
        let links = self
            .kept()
            .map(|kept| {
                kept.links
                    .iter()
                    .map(|made| MadeLink {
                        link: CallLink {
                            mailbox: kept.mailbox,
                            link: made.id,
                            secret: made.secret,
                        },
                        expires: made.expires,
                        previews: made.previews,
                    })
                    .collect()
            })
            .unwrap_or_default();
        // The app learns of a phase that lets this side send only once the frames it sends may go.
        self.sending.allow(self.calls.may_send());
        let snapshot = Snapshot {
            mailbox: self.state,
            links,
            call: self.calls.call(),
            problem: self.problem,
            wake_key: self.wake_key.clone(),
            wakes_gone: self.wakes_gone,
        };
        let mut shared = self.shared.lock().unwrap_or_else(PoisonError::into_inner);
        if *shared != snapshot {
            *shared = snapshot;
            drop(shared);
            (self.changed)();
        }
    }

    /// Leaves any call so the other side hears it end, and closes the lines, each once its far end closes too or the wait is up.
    fn quit(&mut self) {
        self.calls.leave();
        self.carry_out();
        let mut lines: Vec<Line> = self.closing.drain(..).map(|(line, _)| line).collect();
        lines.extend(self.caller.take().map(|(_, line)| line));
        lines.extend(self.owner.take());
        *self
            .sending
            .peer
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = None;
        if let Some((_, peer)) = self.peer.take() {
            peer.stop_and_wait();
        }
        for line in &mut lines {
            let _ = line.close(None);
        }
        let until = Instant::now() + QUIT_WAIT;
        while !lines.is_empty() && Instant::now() < until {
            lines.retain_mut(goodbye);
            std::thread::sleep(Duration::from_millis(5));
        }
        self.publish();
    }
}

/// Sends what a closing line has left and reads it until its far end closes too, so dropping it can't lose what was said; false once it has.
fn goodbye(line: &mut Line) -> bool {
    if !line::flush(line) {
        return false;
    }
    loop {
        match line::hear(line) {
            Heard::Nothing => return true,
            Heard::Closed => return false,
            Heard::Text(_) | Heard::Other => {}
        }
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs())
        .unwrap_or(0)
}

fn random<const BYTES: usize>() -> [u8; BYTES] {
    let mut bytes = [0; BYTES];
    getrandom::fill(&mut bytes).expect("the system gives random numbers");
    bytes
}
