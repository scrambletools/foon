//! foon's mailbox service as a server of its own: the mailboxes internet calls ring through, for one machine to run in place of the Cloudflare Worker in `service/`.
//!
//! `/mailbox/<mailbox>` is the owner's WebSocket, opened with its key, and `/<mailbox>.<link>` a caller's, as call-mailbox's [`Route`](call_mailbox::Route) has them. Each mailbox is a file in a folder, or kept in memory for trying calls. The server speaks TLS from certificate files it loads again once they change, or plain WebSockets behind a proxy or on this computer.

mod connection;
mod host;
mod storage;
mod tls;
mod wake;

use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use call_mailbox::{MailboxId, WakeKey};
use tokio::net::TcpListener;
use tokio::sync::{Semaphore, mpsc, oneshot};
use tokio::time::timeout;

pub use tls::TlsFiles;
pub use wake::key_kept;

use crate::connection::HANDSHAKE_WAIT;
use crate::host::{Hosts, Wake, unix_now};
use crate::storage::Storage;
use crate::tls::Certificates;

/// How often expired links go, and the certificate files are looked at again.
const SWEEP_EVERY: Duration = Duration::from_secs(3600);

/// The most connections at once.
const CONNECTIONS_MOST: usize = 20_000;

/// How long to wait before accepting again when accepting fails, as when the process is out of file handles.
const ACCEPT_AGAIN: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// The address to listen at, such as `0.0.0.0:443`.
    pub listen: String,
    /// The folder to keep the mailboxes in, or none to keep them in memory.
    pub data: Option<PathBuf>,
    /// The certificate to speak TLS with, or none for plain WebSockets.
    pub tls: Option<TlsFiles>,
    /// The relays each call's two sides are given, the same for every call; none by default.
    pub relays: Vec<call_mailbox::Relay>,
    /// The key that wakes phones for their rings, or none to wake nobody.
    pub wake_key: Option<WakeKey>,
}

impl Default for Settings {
    /// Any free port on this computer, in memory, without TLS: for tests.
    fn default() -> Settings {
        Settings {
            listen: "127.0.0.1:0".into(),
            data: None,
            tls: None,
            relays: Vec::new(),
            wake_key: None,
        }
    }
}

/// What the server's connections share.
pub(crate) struct Shared {
    hosts: Hosts,
    certificates: Option<Mutex<Certificates>>,
    connections: Arc<Semaphore>,
    next: AtomicU64,
}

/// The server, running on a thread of its own until dropped.
pub struct Server {
    address: SocketAddr,
    tls: bool,
    shared: Arc<Shared>,
    stop: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    /// Starts the server, once its address, storage and certificate are all ready.
    pub fn start(settings: Settings) -> io::Result<Server> {
        let listener = std::net::TcpListener::bind(&settings.listen)?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let certificates = settings.tls.map(Certificates::load).transpose()?;
        let tls = certificates.is_some();
        let (wakes, woken) = mpsc::unbounded_channel();
        let public = settings.wake_key.as_ref().map(WakeKey::public);
        let shared = Arc::new(Shared {
            hosts: Hosts::new(
                Storage::open(settings.data)?,
                settings.relays,
                public,
                wakes,
            ),
            certificates: certificates.map(Mutex::new),
            connections: Arc::new(Semaphore::new(CONNECTIONS_MOST)),
            next: AtomicU64::new(1),
        });
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let (stop, stopped) = oneshot::channel();
        let thread = std::thread::Builder::new()
            .name("mailbox server".into())
            .spawn({
                let shared = shared.clone();
                let wake_key = settings.wake_key;
                move || runtime.block_on(run(listener, shared, stopped, wake_key, woken))
            })?;
        Ok(Server {
            address,
            tls,
            shared,
            stop: Some(stop),
            thread: Some(thread),
        })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// The service as foon's settings name it.
    pub fn service(&self) -> String {
        let scheme = if self.tls { "https" } else { "http" };
        format!("{scheme}://{}", self.address)
    }

    /// How many links `mailbox` holds.
    pub fn links_held(&self, mailbox: MailboxId) -> usize {
        self.shared.hosts.links_held(mailbox)
    }

    /// Runs until the process ends.
    pub fn wait(mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }

    /// Cuts the owner's line once its mailbox has made the next link, before the owner hears of it.
    #[cfg(feature = "testing")]
    pub fn cut_after_link(&self) {
        self.shared
            .hosts
            .cut_after_link
            .store(true, Ordering::Relaxed);
    }

    /// Whether the line cut asked for has yet to happen.
    #[cfg(feature = "testing")]
    pub fn cut_pending(&self) -> bool {
        self.shared.hosts.cut_after_link.load(Ordering::Relaxed)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

async fn run(
    listener: std::net::TcpListener,
    shared: Arc<Shared>,
    stopped: oneshot::Receiver<()>,
    wake_key: Option<WakeKey>,
    woken: mpsc::UnboundedReceiver<Wake>,
) {
    let listener = match TcpListener::from_std(listener) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("foon-mailbox: could not listen: {error}");
            return;
        }
    };
    tokio::select! {
        () = accept(listener, shared.clone()) => {}
        () = sweep(shared.clone()) => {}
        () = wake::wake(wake_key, woken, shared) => {}
        _ = stopped => {}
    }
}

async fn accept(listener: TcpListener, shared: Arc<Shared>) {
    loop {
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            Err(_) => {
                tokio::time::sleep(ACCEPT_AGAIN).await;
                continue;
            }
        };
        let Ok(permit) = shared.connections.clone().try_acquire_owned() else {
            continue;
        };
        let _ = stream.set_nodelay(true);
        let number = shared.next.fetch_add(1, Ordering::Relaxed);
        let acceptor = shared.certificates.as_ref().map(|certificates| {
            certificates
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .acceptor()
        });
        let shared = shared.clone();
        tokio::spawn(async move {
            let _permit = permit;
            match acceptor {
                Some(acceptor) => {
                    if let Ok(Ok(stream)) = timeout(HANDSHAKE_WAIT, acceptor.accept(stream)).await {
                        connection::serve(stream, shared, number).await;
                    }
                }
                None => connection::serve(stream, shared, number).await,
            }
        });
    }
}

async fn sweep(shared: Arc<Shared>) {
    let mut every = tokio::time::interval(SWEEP_EVERY);
    loop {
        every.tick().await;
        shared.hosts.sweep(unix_now());
        if let Some(certificates) = &shared.certificates {
            certificates
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .refresh();
        }
    }
}
