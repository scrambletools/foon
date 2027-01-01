//! Calls between computers over the internet, rung through foon's mailbox service.
//!
//! A call link names its maker's mailbox on the service and carries a
//! secret the service never sees. Opening a link connects to that
//! mailbox, which rings the maker's app; the two apps then pass the
//! call's messages through the mailbox until the call ends, each proving
//! with the link's secret that it holds the link. The calls run on a
//! thread of their own ([`start`]), which keeps a connection to this
//! computer's own mailbox once it has made a link, and the app follows
//! them through [`InternetCalling`].
//!
//! Once the maker's app rings, the caller offers a WebRTC session for the
//! call's sound and picture, and the maker answers it if the call is
//! taken, each description vouched for with the link's secret so the
//! service can't put its own keys in. The app gives the call coded frames
//! through [`Sending`] and gets the other side's through
//! [`InternetCalling::media`].

mod calls;
mod hmac;
mod line;
mod peer;
mod proof;
mod relay;
mod running;
mod store;
mod stun;
mod turn;

use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

pub use call_mailbox::{CallId, CallLink, LinkId, NAME_MOST};
pub use peer::{Frame, Kind, MOST_RATE, Media, MediaState, Sending};

use running::{Input, Running};

/// How a call stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Rung, and waiting for the maker's app to say it rings.
    Calling,
    /// The maker's app rings.
    Ringing,
    /// This computer rings, for an answer.
    Incoming,
    /// Answered: both are in the call.
    InCall,
    /// Over, and why.
    Ended(Ended),
}

/// Why a call is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// This side cancelled, declined or hung up.
    Left,
    /// The maker declined.
    Declined,
    /// The maker is in another call.
    Busy,
    /// The maker's app rang for long with no answer.
    NoAnswer,
    /// The service or the maker's app could not be reached, or the maker's app did not ring.
    Unreachable,
    /// The link expired or was withdrawn.
    Unavailable,
    /// The caller gave up before this side answered.
    Missed,
    /// The other side hung up.
    HungUp,
    /// The other side went quiet.
    Lost,
}

/// A call, as the app shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub id: CallId,
    /// The other side's name, once it said it: the maker's as it rings, the caller's with the ring.
    pub name: String,
    /// This side opened the link.
    pub outgoing: bool,
    pub phase: Phase,
    /// In the call, the other side has gone unheard a while; unheard for longer, the call is lost.
    pub quiet: bool,
    /// How the call's sound and picture get through.
    pub media: MediaState,
    /// Whether the maker's app sees and hears the caller while it rings.
    pub preview: Preview,
    /// For a call made here, whether the person lets the maker's app see and hear them while it rings, and whether they may still change it: until the ring goes, and after only if it let one.
    pub permits: bool,
    pub may_permit: bool,
}

/// How a preview stands: while the call rings, the maker's app sees and hears the caller, who has let it, and sends nothing back until it answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Preview {
    /// None runs: the ring didn't let one, the maker's app didn't ask, the caller said no, or the call was answered.
    #[default]
    Off,
    /// The maker's app asked, and waits for the caller's answer.
    Asked,
    /// The caller lets it run.
    Running,
}

/// A link this computer made, when it expires in seconds since 1970, if it does, and whether this side asks its callers to let it see and hear them while their calls ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MadeLink {
    pub link: CallLink,
    pub expires: Option<u64>,
    pub previews: bool,
}

/// How this computer's own mailbox stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MailboxState {
    /// None yet: one is made with the first link.
    #[default]
    NotMade,
    Connecting,
    /// Connected, so its links ring here.
    Connected,
    /// Not connected, and trying again.
    Down,
}

/// What went wrong with the last thing asked of the mailbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// The mailbox holds as many links as it may, so the last asked for was not made.
    TooManyLinks,
}

/// The calls and links, for the app.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub mailbox: MailboxState,
    /// The links this computer made that have not expired, oldest first.
    pub links: Vec<MadeLink>,
    pub call: Option<Call>,
    pub problem: Option<Problem>,
    /// The key a phone's app gets a token with, once [`InternetCalling::ask_wake_key`] asked and the service has one.
    pub wake_key: Option<String>,
    /// Whether the service wakes iPhones, by the token Apple gives their app.
    pub wakes_apple: bool,
    /// How often the mailbox said that the token left with [`InternetCalling::wake_by`] is no more.
    pub wakes_gone: u32,
}

/// What the calls start with.
#[derive(Debug, Clone)]
pub struct Settings {
    /// The mailbox service, as `https://host`, or `http://host:port` for a test server without TLS.
    pub service: String,
    /// The name calls show the other side.
    pub name: String,
    /// The file the mailbox's key and the links' secrets are kept in.
    pub store: PathBuf,
    /// The STUN servers that tell this computer its address outside its network, as `host:port`.
    pub stun: Vec<String>,
    /// Which ways to the other side calls offer: every way in use, or only a relay, to test relays.
    pub routing: Routing,
    /// The most bits a second a call sends, and asks of the other side; [`Sending::set_most`] changes it.
    pub most: u64,
}

/// Which ways to the other side a call offers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Routing {
    /// This computer's own addresses, those the STUN servers saw, and the relays its mailbox gives.
    #[default]
    Every,
    /// Only a relay, over any transport.
    Relayed,
    /// Only a relay reached over TLS, as on a network that lets little but HTTPS through.
    RelayedOverTls,
}

/// Starts the calls on a thread of their own, calling `changed` from it whenever the snapshot changes.
pub fn start(
    settings: Settings,
    changed: impl Fn() + Send + 'static,
) -> io::Result<InternetCalling> {
    let shared = Arc::new(Mutex::new(Snapshot::default()));
    let (sending, media) = (Sending::default(), MediaSink::default());
    sending.set_most(settings.most);
    let running = Running::new(
        settings,
        shared.clone(),
        Box::new(changed),
        sending.clone(),
        media.clone(),
    )?;
    let (sender, inputs) = mpsc::channel();
    let thread = std::thread::Builder::new()
        .name("internet calls".into())
        .spawn(move || running.run(inputs))?;
    Ok(InternetCalling {
        sender,
        shared,
        sending,
        media,
        thread: Some(thread),
    })
}

/// The calls, for the app: what it asks of them, and how they stand.
pub struct InternetCalling {
    sender: Sender<Input>,
    shared: Arc<Mutex<Snapshot>>,
    sending: Sending,
    media: MediaSink,
    thread: Option<JoinHandle<()>>,
}

/// Where the next call's sound and picture go to the app.
pub(crate) type MediaSink = Arc<Mutex<Option<Sender<Media>>>>;

impl InternetCalling {
    pub fn snapshot(&self) -> Snapshot {
        self.shared
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Makes a link lasting `lasts`, or until withdrawn, and the mailbox too if there is none yet.
    pub fn make_link(&self, lasts: Option<Duration>) {
        self.send(Input::MakeLink(lasts));
    }

    pub fn withdraw(&self, link: LinkId) {
        self.send(Input::Withdraw(link));
    }

    /// Rings the maker of `link`, letting its app see and hear this side while it rings if `preview`.
    pub fn open(&self, link: CallLink, preview: bool) {
        self.send(Input::Open(link, preview));
    }

    /// For the call this side made, whether the person still lets the maker's app see and hear them while it rings.
    pub fn permit_preview(&self, permit: bool) {
        self.send(Input::PermitPreview(permit));
    }

    /// Whether this side asks the callers of `link` to let it see and hear them while their calls ring.
    pub fn previews(&self, link: LinkId, previews: bool) {
        self.send(Input::Previews(link, previews));
    }

    /// Answers the call that rings here.
    pub fn answer(&self, accept: bool) {
        self.send(Input::Answer(accept));
    }

    /// Cancels the ring, declines it, or hangs up.
    pub fn leave(&self) {
        self.send(Input::Leave);
    }

    /// Lets the last call go once it is over.
    pub fn dismiss(&self) {
        self.send(Input::Dismiss);
    }

    /// Asks the mailbox for the key a phone's app gets the token with that wakes it for a ring.
    pub fn ask_wake_key(&self) {
        self.send(Input::AskWakeKey);
    }

    /// Leaves the mailbox the token that wakes this phone for a ring, or takes it back.
    pub fn wake_by(&self, token: Option<String>) {
        self.send(Input::WakeBy(token));
    }

    /// This phone was woken for a ring: a line that went stale as it slept is opened again at once.
    pub fn woken(&self) {
        self.send(Input::Woken);
    }

    /// Where this side's coded sound and picture go to the call.
    pub fn sending(&self) -> Sending {
        self.sending.clone()
    }

    /// Where calls from now on bring the other side's coded sound and picture, in place of any earlier receiver.
    pub fn media(&self) -> Receiver<Media> {
        let (sink, media) = mpsc::channel();
        *self.media.lock().unwrap_or_else(PoisonError::into_inner) = Some(sink);
        media
    }

    fn send(&self, input: Input) {
        let _ = self.sender.send(input);
    }
}

impl Drop for InternetCalling {
    /// Leaves any call, so the other side hears it end, and stops the thread.
    fn drop(&mut self) {
        self.send(Input::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// A name as calls show it: without control characters or space around it, and at most [`NAME_MOST`] bytes.
pub fn name_shown(typed: &str) -> String {
    let mut shown = String::new();
    for character in typed
        .trim()
        .chars()
        .filter(|character| !character.is_control())
    {
        if shown.len() + character.len_utf8() > NAME_MOST {
            break;
        }
        shown.push(character);
    }
    shown.trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_shown_clean_and_short() {
        assert_eq!(name_shown("  Mac mini\n"), "Mac mini");
        assert_eq!(name_shown("Desk\u{7}top"), "Desktop");
        let long = "é".repeat(40);
        let shown = name_shown(&long);
        assert!(shown.len() <= NAME_MOST);
        assert_eq!(shown, "é".repeat(32));
    }
}
