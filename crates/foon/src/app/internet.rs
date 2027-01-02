//! Calls over the internet: the call links this computer makes and opens,
//! the calls they ring, and an internet call's camera, microphone and
//! speaker.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use iced::Task;
use internet_calling::{
    CallId, CallLink, Frame, InternetCalling, Kind, LinkId, Media, MediaState, Phase, Preview,
    Sending, Snapshot,
};
use scramble_media::call::{
    CodedPicture, FarEnd, Hearing, LEAST_BITS, SOUND_BITS, Showing, Speaking,
};
use scramble_media::capture::Camera;
use scramble_media::{LiveCodec, LiveItem, LivePicture, LiveVideo};

use super::call::CallAction;
use super::{Foon, Message, waking};
use crate::External;

/// The most pictures a second an internet call sends, and the rate it
/// starts at before the network says what it bears.
const PICTURE_RATE: u32 = 30;
const START_BITS: u64 = 1_000_000;

/// The share in percent of what the network bears that the pictures
/// take, once the sound has its own.
const PICTURE_SHARE: u64 = 85;

/// How many of the other side's pictures may wait for the window, a
/// second's worth, as they can come in a burst. The reader takes each as
/// it comes, so the room adds no delay.
const PICTURES_WAITING: usize = 30;

/// How many of this side's own pictures may wait to be shown.
const OWN_WAITING: usize = 8;

/// How often the other side is asked again for a key picture while the
/// pictures wait for one.
const KEY_ASK_AGAIN: Duration = Duration::from_secs(1);

/// How long a call link lasts, as the home window offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lasting {
    Hour,
    #[default]
    Day,
    Week,
    /// Until withdrawn.
    Always,
}

impl Lasting {
    pub const ALL: [Lasting; 4] = [Lasting::Hour, Lasting::Day, Lasting::Week, Lasting::Always];

    fn duration(self) -> Option<Duration> {
        const HOUR: u64 = 60 * 60;
        match self {
            Lasting::Hour => Some(Duration::from_secs(HOUR)),
            Lasting::Day => Some(Duration::from_secs(24 * HOUR)),
            Lasting::Week => Some(Duration::from_secs(7 * 24 * HOUR)),
            Lasting::Always => None,
        }
    }

    pub fn label(self) -> String {
        match self {
            Lasting::Hour => crate::fl!("home-link-lasting-hour"),
            Lasting::Day => crate::fl!("home-link-lasting-day"),
            Lasting::Week => crate::fl!("home-link-lasting-week"),
            Lasting::Always => crate::fl!("home-link-lasting-always"),
        }
    }
}

/// How long foon waits for its next token, where the push service gave up `gone` in this run.
fn next_token(gone: u32) -> Duration {
    Duration::from_secs(match gone {
        0..=3 => 0,
        4 => 30,
        5 => 2 * 60,
        6 => 10 * 60,
        _ => 60 * 60,
    })
}

/// What the home window's internet part asks.
#[derive(Debug, Clone)]
pub enum LinkAction {
    Make,
    Lasting(Lasting),
    Copy(CallLink),
    Withdraw(LinkId),
    /// The link pasted or typed to call, as it now reads.
    Typed(String),
    Open,
    /// Whether the next call lets the other side see and hear this side while it rings.
    Preview(bool),
    /// Whether this side asks the callers of a link to let it see and hear them while their calls ring.
    Previews(LinkId, bool),
}

/// The home window's internet part, as it was left.
#[derive(Debug, Default)]
pub(crate) struct LinkForm {
    pub(crate) typed: String,
    pub(crate) lasting: Lasting,
    /// What was typed is no call link.
    pub(crate) unreadable: bool,
    /// The link last copied, to say so.
    pub(crate) copied: Option<LinkId>,
    /// The next call lets the other side see and hear this side while it rings: off again once it is made.
    pub(crate) preview: bool,
}

/// Internet calls while Settings have them on.
pub(crate) struct Internet {
    pub(crate) calling: Arc<InternetCalling>,
    pub(crate) snapshot: Snapshot,
    /// The name the calls were started with.
    name: String,
    /// The mailbox service they ring through.
    service: String,
    /// Where the other side's sound and pictures go, in the call under way.
    route: Arc<Mutex<Option<Route>>>,
    sides: Option<Sides>,
    /// Who was last asked for a token, as `waking::waker` says it.
    registered: Option<String>,
}

/// The call under way's own camera, microphone and speaker.
struct Sides {
    call: CallId,
    start: Instant,
    /// None while this side only sees and hears a caller's preview.
    microphone: Option<CallMicrophone>,
    showing: Option<Showing>,
    /// What the pictures may take of the network, as it last said.
    bits: u64,
    /// What keeps the camera from the call.
    problems: Vec<String>,
    sent: Arc<Sent>,
    /// Whether the call's media was connected when last looked, as
    /// pictures sent before it connects are lost.
    connected: bool,
}

impl Sides {
    /// Says in foon's log what the call carried, as it ends.
    fn tell(&self, route: Option<&Route>) {
        let coded = self
            .showing
            .as_ref()
            .and_then(Showing::encoder)
            .map(|encoder| format!(" coded by {encoder}"))
            .unwrap_or_default();
        let size = self
            .showing
            .as_ref()
            .and_then(Showing::size)
            .map(|(width, height)| format!(" at {width}x{height}"))
            .unwrap_or_default();
        let sounds = route.map_or(0, |route| route.sounds);
        let came = route.and_then(|route| route.pictures.as_ref()).map_or_else(
            || format!("brought {sounds} sound frames and no pictures"),
            |pictures| {
                format!(
                    "brought {sounds} sound frames and {} pictures ({} key), passing over {} that waited for a key picture, after {} losses and {} times the window was full (first at {:?}); the first came {:?} into the call",
                    pictures.shown,
                    pictures.keys,
                    pictures.passed,
                    pictures.lost,
                    pictures.crowded,
                    pictures.crowded_at,
                    pictures.first,
                )
            },
        );
        let heard = route.map_or_else(String::new, |route| {
            format!(
                "; it covered {} sound frames that didn't come in time, and its sound waited {:?} for late ones at the end",
                route.hearing.covered(),
                route.hearing.delay(),
            )
        });
        eprintln!(
            "foon: the internet call sent {} sound frames and {} pictures ({} key){coded}{size}, and {came}{heard}",
            self.sent.sounds.load(Ordering::Relaxed),
            self.sent.pictures.load(Ordering::Relaxed),
            self.sent.keys.load(Ordering::Relaxed),
        );
    }
}

/// The call's microphone, opened on a thread of its own, as a Mac's takes seconds and the camera and window shouldn't wait for it.
struct CallMicrophone {
    held: Arc<Mutex<HeldMicrophone>>,
}

#[derive(Default)]
struct HeldMicrophone {
    speaking: Option<Speaking>,
    /// Whether the microphone is muted, or is to be once it opens.
    muted: bool,
    /// Why it didn't open.
    problem: Option<String>,
    /// Whether the call ended, so a microphone that opens after it closes again.
    ended: bool,
}

impl CallMicrophone {
    /// Opens the microphone through `start`, which is handed whether it starts muted.
    fn open(
        muted: bool,
        start: impl FnOnce(bool) -> Result<Speaking, String> + Send + 'static,
    ) -> Self {
        let held = Arc::new(Mutex::new(HeldMicrophone {
            muted,
            ..HeldMicrophone::default()
        }));
        let opening = held.clone();
        let spawned = std::thread::Builder::new()
            .name("foon-call-microphone".into())
            .spawn(move || {
                let opened = start(muted);
                let mut held = opening.lock().unwrap_or_else(PoisonError::into_inner);
                match opened {
                    Ok(speaking) => {
                        // Muted or unmuted while it opened.
                        speaking.set_muted(held.muted);
                        if !held.ended {
                            held.speaking = Some(speaking);
                        }
                    }
                    Err(error) => held.problem = Some(error),
                }
            });
        if let Err(error) = spawned {
            held.lock().unwrap_or_else(PoisonError::into_inner).problem = Some(error.to_string());
        }
        Self { held }
    }

    fn set_muted(&self, muted: bool) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.muted = muted;
        if let Some(speaking) = &held.speaking {
            speaking.set_muted(muted);
        }
    }

    /// Why the microphone didn't open, once that's known.
    fn problem(&self) -> Option<String> {
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .problem
            .clone()
    }
}

impl Drop for CallMicrophone {
    fn drop(&mut self) {
        let speaking = {
            let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
            held.ended = true;
            held.speaking.take()
        };
        drop(speaking);
    }
}

/// How many sound frames and pictures this side sent.
#[derive(Default)]
struct Sent {
    sounds: AtomicU64,
    pictures: AtomicU64,
    keys: AtomicU64,
}

/// Where the pump puts the other side's sound and pictures, and how many
/// sound frames came.
struct Route {
    hearing: Arc<Hearing>,
    /// None until the call's window takes the pictures, as those before
    /// would only crowd it.
    pictures: Option<PictureRoute>,
    sounds: u64,
}

/// The other side's pictures on their way to the call's window.
struct PictureRoute {
    to: SyncSender<LiveItem>,
    seen: Arc<Mutex<Option<Instant>>>,
    /// The pictures wait for a key one, as at the start or after one was
    /// lost, and when the other side was last asked for it.
    want_key: bool,
    asked: Option<Instant>,
    /// How many went to the window, how many were passed over waiting
    /// for a key picture, and how many key ones came.
    shown: u64,
    passed: u64,
    keys: u64,
    /// How often something before a picture was lost, and how often the
    /// window had no room for one.
    lost: u64,
    crowded: u64,
    /// When the window was first found full, the first few times, from
    /// the call's start.
    crowded_at: Vec<Duration>,
    /// When the call started, and how long after it the first picture
    /// went to the window.
    start: Instant,
    first: Option<Duration>,
}

impl PictureRoute {
    fn new(to: SyncSender<LiveItem>, seen: Arc<Mutex<Option<Instant>>>, start: Instant) -> Self {
        Self {
            to,
            seen,
            want_key: true,
            asked: None,
            shown: 0,
            passed: 0,
            keys: 0,
            lost: 0,
            crowded: 0,
            crowded_at: Vec::new(),
            start,
            first: None,
        }
    }

    /// A picture came, `whole` unless something before it was lost.
    fn came(&mut self, data: &[u8], whole: bool, sending: &Sending) {
        let key = h264_key(data);
        if key {
            self.keys += 1;
        }
        if !whole {
            self.lost += 1;
            if !key {
                self.want_key = true;
            }
        }
        if self.want_key && !key {
            self.passed += 1;
            if self
                .asked
                .is_none_or(|asked| asked.elapsed() >= KEY_ASK_AGAIN)
            {
                sending.want_keyframe();
                self.asked = Some(Instant::now());
            }
            return;
        }
        self.want_key = false;
        *self.seen.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        let picture = LiveItem::Coded(LivePicture {
            codec: LiveCodec::H264,
            data: data.to_vec(),
            key,
            at: None,
        });
        // A picture dropped breaks those after it, until a key one.
        if self.to.try_send(picture).is_ok() {
            self.shown += 1;
            self.first.get_or_insert_with(|| self.start.elapsed());
        } else {
            if !self.want_key && self.crowded_at.len() < 5 {
                self.crowded_at.push(self.start.elapsed());
            }
            self.want_key = true;
            self.passed += 1;
            self.crowded += 1;
        }
    }
}

/// Hands the other side's sound and pictures on as they come, and what
/// the network says to the app, until the calls stop.
fn pump(media: &Receiver<Media>, route: &Mutex<Option<Route>>, sending: &Sending) {
    while let Ok(media) = media.recv() {
        match media {
            Media::Frame { frame, whole } => {
                let mut route = route.lock().unwrap_or_else(PoisonError::into_inner);
                let Some(route) = route.as_mut() else {
                    continue;
                };
                match frame.kind {
                    Kind::Sound => {
                        route.sounds += 1;
                        route.hearing.heard(frame.time, frame.data.to_vec());
                    }
                    Kind::Picture => {
                        if let Some(pictures) = &mut route.pictures {
                            pictures.came(&frame.data, whole, sending);
                        }
                    }
                }
            }
            Media::Rate(bits) => crate::post(External::InternetRate(bits)),
            Media::KeyframeWanted => crate::post(External::InternetKeyframe),
        }
    }
}

/// Whether an H.264 access unit in Annex B needs no picture before it:
/// it holds an IDR slice or the parameter sets one follows.
fn h264_key(data: &[u8]) -> bool {
    data.windows(4)
        .any(|unit| unit[..3] == [0, 0, 1] && matches!(unit[3] & 0x1f, 5 | 7))
}

/// What the pictures may take of what the network bears.
fn picture_bits(network: u64) -> u64 {
    (network.saturating_sub(u64::from(SOUND_BITS)) * PICTURE_SHARE / 100).max(LEAST_BITS)
}

/// An internet call as the call's window shows it, as it shows an AVB
/// call.
pub(crate) fn as_shown(call: &internet_calling::Call) -> tslan_av_calling::Call {
    use internet_calling::Ended as Why;
    use tslan_av_calling::Ended;
    let phase = match call.phase {
        Phase::Calling => tslan_av_calling::Phase::Calling,
        Phase::Ringing => tslan_av_calling::Phase::Ringing,
        Phase::Incoming => tslan_av_calling::Phase::Incoming,
        Phase::InCall => tslan_av_calling::Phase::InCall,
        Phase::Ended(why) => tslan_av_calling::Phase::Ended(match why {
            Why::Left => Ended::Left,
            Why::Declined => Ended::Declined,
            Why::Busy => Ended::Busy,
            Why::NoAnswer => Ended::NoAnswer,
            Why::Unreachable => Ended::Unreachable,
            Why::Unavailable => Ended::Unavailable,
            Why::Missed => Ended::Missed,
            Why::HungUp => Ended::HungUp,
            Why::Lost => Ended::Lost,
        }),
    };
    tslan_av_calling::Call {
        id: call.id.0,
        name: call.name.clone(),
        outgoing: call.outgoing,
        phase,
        peer: None,
        // Its sound and pictures not getting through reads as the other
        // side unheard.
        quiet: call.quiet || matches!(call.media, MediaState::Interrupted | MediaState::Failed),
        preview: match call.preview {
            Preview::Off => tslan_av_calling::Preview::Off,
            Preview::Asked => tslan_av_calling::Preview::Asked,
            Preview::Running => tslan_av_calling::Preview::Running,
        },
        permits: call.permits,
        may_permit: call.may_permit,
    }
}

/// How long a link has left, as the home window says it.
pub(crate) fn ends(expires: Option<u64>) -> String {
    let Some(expires) = expires else {
        return crate::fl!("home-link-lasting-always");
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    match left(expires.saturating_sub(now)) {
        Left::Minutes(count) => crate::fl!("home-link-ends-minutes", count = count),
        Left::Hours(count) => crate::fl!("home-link-ends-hours", count = count),
        Left::Days(count) => crate::fl!("home-link-ends-days", count = count),
    }
}

#[derive(Debug, PartialEq)]
enum Left {
    Minutes(u64),
    Hours(u64),
    Days(u64),
}

fn left(seconds: u64) -> Left {
    let nearest = |unit: u64| (seconds + unit / 2) / unit;
    if nearest(60) < 60 {
        Left::Minutes(nearest(60).max(1))
    } else if nearest(60 * 60) < 48 {
        Left::Hours(nearest(60 * 60))
    } else {
        Left::Days(nearest(24 * 60 * 60))
    }
}

/// A link shortened to show: where it goes and the start of its name.
pub(crate) fn short(link: &CallLink) -> String {
    let whole = link.to_string();
    let shown = whole
        .strip_prefix("https://")
        .unwrap_or(&whole)
        .split('#')
        .next()
        .unwrap_or_default();
    let most = if super::phone::on_phone() { 16 } else { 24 };
    match shown.char_indices().nth(most) {
        Some((at, _)) => format!("{}…", &shown[..at]),
        None => shown.to_owned(),
    }
}

/// What internet calls start with, where `settings` have them on.
pub(crate) fn calling_settings(
    settings: &crate::settings::Settings,
    routing: internet_calling::Routing,
) -> Option<internet_calling::Settings> {
    Some(internet_calling::Settings {
        service: settings.internet_service(),
        name: internet_calling::name_shown(&super::call::name_of(settings)),
        store: crate::paths::internet_store().filter(|_| settings.internet_calls)?,
        stun: settings.stun.clone(),
        routing,
        most: settings.quality.most_bits(),
    })
}

impl Foon {
    /// Starts internet calls while Settings have them on, else stops
    /// them, as at start and whenever those change.
    pub(crate) fn apply_internet(&mut self) {
        if self.internet.take().is_some() {
            waking::release();
        }
        self.internet_error = None;
        let routing = self
            .link_testing
            .as_ref()
            .map_or(internet_calling::Routing::Every, |testing| testing.routing);
        let Some(settings) = calling_settings(&self.settings, routing) else {
            return;
        };
        let name = settings.name.clone();
        match waking::adopt(settings) {
            Ok(calling) => {
                let route = Arc::new(Mutex::new(None));
                let (media, sending, pumped) = (calling.media(), calling.sending(), route.clone());
                let pumping = std::thread::Builder::new()
                    .name("foon-internet-media".into())
                    .spawn(move || pump(&media, &pumped, &sending));
                if let Err(error) = pumping {
                    eprintln!("foon: internet calls will have no sound or pictures: {error}");
                }
                self.internet = Some(Internet {
                    snapshot: calling.snapshot(),
                    calling,
                    name,
                    service: self.settings.internet_service(),
                    route,
                    sides: None,
                    registered: None,
                });
                self.follow_quality();
                self.follow_wake_key();
            }
            Err(error) => {
                self.internet_error = Some(crate::fl!(
                    "internet-could-not-start",
                    error = error.to_string()
                ));
            }
        }
    }

    /// Keeps calls to the quality Settings name, one under way too.
    pub(crate) fn follow_quality(&self) {
        if let Some(internet) = &self.internet {
            let most = self.settings.quality.most_bits();
            internet.calling.sending().set_most(most);
            if let Some(showing) = internet
                .sides
                .as_ref()
                .and_then(|sides| sides.showing.as_ref())
            {
                showing.set_most(self.settings.quality.most_size());
            }
        }
    }

    /// Asks for a token under a new name, as the push service gave the last one up.
    pub(crate) fn next_token(&mut self) {
        if let Some(internet) = &mut self.internet {
            waking::forget();
            internet.registered = None;
            self.follow_wake_key();
        }
    }

    /// Has a ring wake this phone while foon is closed, where Settings say so and there is a link to ring.
    pub(crate) fn follow_wake_key(&mut self) {
        let Some(internet) = self.internet.as_mut().filter(|_| waking::POSSIBLE) else {
            return;
        };
        if !self.settings.ring_while_closed {
            internet.registered = None;
            internet.calling.wake_by(None);
            return;
        }
        let waker = waking::waker(&internet.snapshot);
        if waker.is_none() {
            internet.calling.ask_wake_key();
        }
        let key = waker.filter(|_| !internet.snapshot.links.is_empty());
        if key.is_some() && key != internet.registered {
            waking::register(key.as_deref().unwrap_or_default());
            internet.registered = key;
        }
    }

    /// Starts internet calls again by the name and service Settings now
    /// give, where either changed and no call is under way, or where they
    /// couldn't start.
    pub(crate) fn apply_internet_changes(&mut self) {
        let name = internet_calling::name_shown(&self.call_name());
        let changed = match &self.internet {
            Some(internet) => {
                (internet.name != name || internet.service != self.settings.internet_service())
                    && internet.snapshot.call.is_none()
            }
            None => self.internet_error.is_some(),
        };
        if changed {
            self.apply_internet();
        }
    }

    /// The internet call, where one rings, lasts or shows how it ended.
    pub(crate) fn internet_call(&self) -> Option<&internet_calling::Call> {
        self.internet.as_ref()?.snapshot.call.as_ref()
    }

    /// The internet calls changed: an internet call that rings into an
    /// AVB one is turned away, and the call's window, sound and pictures
    /// follow.
    pub(crate) fn internet_changed(&mut self) -> Task<Message> {
        let mut wakes = false;
        let mut rings = false;
        if let Some(internet) = &mut self.internet {
            let earlier = std::mem::replace(&mut internet.snapshot, internet.calling.snapshot());
            wakes = waking::waker(&earlier) != waking::waker(&internet.snapshot)
                || earlier.links.len() != internet.snapshot.links.len();
            let gone = internet.snapshot.wakes_gone;
            if gone != earlier.wakes_gone {
                let wait = next_token(gone);
                std::thread::spawn(move || {
                    std::thread::sleep(wait);
                    crate::post(crate::External::NextToken);
                });
            }
            let copied = self.link_form.copied;
            if !internet
                .snapshot
                .links
                .iter()
                .any(|made| Some(made.link.link) == copied)
            {
                self.link_form.copied = None;
            }
            let rung = internet
                .snapshot
                .call
                .as_ref()
                .is_some_and(|call| call.phase == Phase::Incoming);
            if rung && self.calls.call.is_some() {
                internet.calling.answer(false);
            }
            rings = rung;
        }
        if wakes {
            self.follow_wake_key();
        }
        self.follow_internet_sides();
        let follow = self.follow_call();
        if waking::accepted() && rings {
            return follow.chain(Task::done(Message::Call(CallAction::Accept)));
        }
        follow
    }

    /// What the home window's internet part asks.
    pub(crate) fn link_action(&mut self, action: LinkAction) -> Task<Message> {
        let Some(internet) = &self.internet else {
            return Task::none();
        };
        match action {
            LinkAction::Make => {
                internet
                    .calling
                    .make_link(self.link_form.lasting.duration());
            }
            LinkAction::Lasting(lasting) => self.link_form.lasting = lasting,
            LinkAction::Copy(link) => {
                self.link_form.copied = Some(link.link);
                return iced::clipboard::write(link.to_string());
            }
            LinkAction::Withdraw(link) => internet.calling.withdraw(link),
            LinkAction::Preview(on) => self.link_form.preview = on,
            LinkAction::Previews(link, on) => internet.calling.previews(link, on),
            LinkAction::Typed(typed) => {
                self.link_form.typed = typed;
                self.link_form.unreadable = false;
            }
            LinkAction::Open => match CallLink::parse(&self.link_form.typed) {
                Some(link) if self.call_free() => {
                    internet.calling.open(link, self.link_form.preview);
                    self.link_form.typed.clear();
                    self.link_form.preview = false;
                }
                Some(_) => {}
                None => self.link_form.unreadable = true,
            },
        }
        Task::none()
    }

    /// What the call's window asks of an internet call.
    pub(crate) fn internet_call_action(&mut self, action: CallAction) {
        let Some(internet) = &mut self.internet else {
            return;
        };
        match action {
            CallAction::Accept => internet.calling.answer(true),
            CallAction::Decline => internet.calling.answer(false),
            CallAction::Leave => internet.calling.leave(),
            CallAction::PermitPreview(permit) => internet.calling.permit_preview(permit),
            CallAction::ToggleMute => {
                self.call_muted = !self.call_muted;
                waking::muted(self.call_muted);
                if let Some(microphone) = internet
                    .sides
                    .as_ref()
                    .and_then(|sides| sides.microphone.as_ref())
                {
                    microphone.set_muted(self.call_muted);
                }
            }
            CallAction::ToggleCamera => {
                self.call_camera_off = !self.call_camera_off;
                if let Some(sides) = &mut internet.sides {
                    sides.showing = None;
                }
                self.call_preview = None;
                if let Some(media) = self.call_media_mut() {
                    media.own = None;
                }
                if !self.call_camera_off {
                    self.start_showing();
                }
                self.follow_call_media();
            }
            _ => {}
        }
    }

    /// The network under the call bears `bits` a second: the pictures take
    /// their share of it.
    pub(crate) fn internet_rate(&mut self, bits: u64) {
        if let Some(sides) = self
            .internet
            .as_mut()
            .and_then(|internet| internet.sides.as_mut())
        {
            sides.bits = picture_bits(bits);
            if let Some(showing) = &sides.showing {
                showing.set_bits(sides.bits);
            }
        }
    }

    /// The other side asks for a key picture.
    pub(crate) fn internet_keyframe(&self) {
        if let Some(showing) = self
            .internet
            .as_ref()
            .and_then(|internet| internet.sides.as_ref())
            .and_then(|sides| sides.showing.as_ref())
        {
            showing.want_key();
        }
    }

    /// What keeps the internet call's microphone or camera from it.
    pub(crate) fn internet_notices(&self) -> Vec<String> {
        self.internet
            .as_ref()
            .and_then(|internet| internet.sides.as_ref())
            .map(|sides| {
                let mut notices = sides.problems.clone();
                if let Some(error) = sides.microphone.as_ref().and_then(CallMicrophone::problem) {
                    notices.insert(0, crate::fl!("call-microphone-error", error = error));
                }
                notices
            })
            .unwrap_or_default()
    }

    /// Has Cisco's OpenH264 ready while Settings turn it on: the one downloaded before, or downloaded now.
    pub(crate) fn follow_openh264(&mut self) -> Task<Message> {
        use crate::openh264::State;
        if !self.settings.openh264 || !crate::openh264::offered() {
            self.openh264 = State::Off;
            return Task::none();
        }
        if matches!(self.openh264, State::Downloading | State::Ready(_)) {
            return Task::none();
        }
        if let Some(path) = crate::openh264::downloaded() {
            self.openh264 = State::Ready(path);
            return Task::none();
        }
        self.openh264 = State::Downloading;
        Task::perform(
            async {
                let (sender, receiver) = iced::futures::channel::oneshot::channel();
                std::thread::spawn(move || {
                    let _ = sender.send(crate::openh264::download());
                });
                receiver
                    .await
                    .unwrap_or_else(|_| Err("the download stopped".to_owned()))
            },
            Message::OpenH264,
        )
    }

    /// How many sound frames and pictures came in the call so far.
    pub(crate) fn preview_carried(&self) -> (u64, u64) {
        self.internet
            .as_ref()
            .and_then(|internet| {
                let route = internet
                    .route
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                route.as_ref().map(|route| {
                    let shown = route.pictures.as_ref().map_or(0, |pictures| pictures.shown);
                    (route.sounds, shown)
                })
            })
            .unwrap_or_default()
    }

    /// The other side's pictures for the call's window, once: the window
    /// shows them from then on.
    pub(crate) fn take_internet_pictures(
        &mut self,
    ) -> Option<(LiveVideo, Arc<Mutex<Option<Instant>>>)> {
        let internet = self.internet.as_ref()?;
        let start = internet.sides.as_ref()?.start;
        let mut route = internet
            .route
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let route = route.as_mut()?;
        let (to, waiting) = mpsc::sync_channel(PICTURES_WAITING);
        let seen = Arc::new(Mutex::new(None));
        route.pictures = Some(PictureRoute::new(to, seen.clone(), start));
        let pictures = LiveVideo::new(Box::new(move |timeout| waiting.recv_timeout(timeout).ok()))
            .coded_as(LiveCodec::H264);
        Some((pictures, seen))
    }

    /// Opens the camera, microphone and speaker as an internet call
    /// starts, and lets them go as it ends. A caller's preview opens
    /// them as it runs, and on the other side only the speaker and the
    /// pictures until it answers.
    fn follow_internet_sides(&mut self) {
        let wanted = self
            .internet_call()
            .filter(|_| self.calls.call.is_none())
            .and_then(|call| {
                let previewing = call.preview == Preview::Running;
                match call.phase {
                    Phase::InCall => Some((call.id, true)),
                    Phase::Ringing if previewing => Some((call.id, true)),
                    Phase::Incoming if previewing => Some((call.id, false)),
                    _ => None,
                }
            });
        let in_call = wanted.map(|(call, _)| call);
        let sends = wanted.is_some_and(|(_, sends)| sends);
        let connected = self
            .internet_call()
            .is_some_and(|call| matches!(call.media, MediaState::Connected));
        let Some(internet) = &mut self.internet else {
            return;
        };
        if let Some(sides) = &mut internet.sides
            && Some(sides.call) == in_call
        {
            // Answered after its preview: the microphone and camera join what it already heard and showed.
            if sends && sides.microphone.is_none() {
                let far = internet
                    .route
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .as_ref()
                    .map(|route| route.hearing.far_end());
                sides.microphone = Some(open_microphone(
                    &internet.calling,
                    self.settings.microphone.clone(),
                    (sides.start, self.call_muted),
                    far,
                    sides.sent.clone(),
                ));
                if !self.call_camera_off {
                    self.start_showing();
                }
                return;
            }
            // The key picture sent before the media connected was lost, so another goes as it connects.
            if connected
                && !sides.connected
                && let Some(showing) = &sides.showing
            {
                showing.want_key();
            }
            sides.connected = connected;
            return;
        }
        let route = internet
            .route
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(sides) = internet.sides.take() {
            self.call_preview = None;
            sides.tell(route.as_ref());
        }
        let Some(call) = in_call else {
            return;
        };
        let start = Instant::now();
        let hearing = Arc::new(Hearing::start(
            self.settings.audio_device.clone(),
            self.settings.volume,
            false,
        ));
        let sent = Arc::new(Sent::default());
        let microphone = sends.then(|| {
            open_microphone(
                &internet.calling,
                self.settings.microphone.clone(),
                (start, self.call_muted),
                Some(hearing.far_end()),
                sent.clone(),
            )
        });
        *internet
            .route
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(Route {
            hearing,
            pictures: None,
            sounds: 0,
        });
        internet.sides = Some(Sides {
            call,
            start,
            microphone,
            showing: None,
            bits: START_BITS.min(picture_bits(self.settings.quality.most_bits())),
            problems: Vec::new(),
            sent,
            connected,
        });
        if sends && !self.call_camera_off {
            self.start_showing();
        }
    }

    /// Sends the camera Settings name for internet calls, or the first,
    /// in the call under way, and shows it in the call's window.
    fn start_showing(&mut self) {
        // The mirror may still have the camera.
        self.release_mirror();
        let camera = internet_camera(self.settings.internet_camera.as_deref());
        let openh264 = match &self.openh264 {
            crate::openh264::State::Ready(path) => Some(path.clone()),
            _ => None,
        };
        let Some(internet) = &mut self.internet else {
            return;
        };
        let Some(sides) = internet
            .sides
            .as_mut()
            .filter(|sides| sides.microphone.is_some())
        else {
            return;
        };
        let Some(camera) = camera else {
            sides.problems.push(crate::fl!("call-camera-none"));
            return;
        };
        let (own, taken) = mpsc::sync_channel(OWN_WAITING);
        let sending = internet.calling.sending();
        let sent = sides.sent.clone();
        // A picture this side misses of its own breaks those after it, until a key one.
        let mut broken = false;
        let send = move |picture: CodedPicture| {
            if !broken || picture.key {
                broken = own
                    .try_send(LiveItem::Coded(LivePicture {
                        codec: LiveCodec::H264,
                        data: picture.data.clone(),
                        key: picture.key,
                        at: None,
                    }))
                    .is_err();
            }
            sent.pictures.fetch_add(1, Ordering::Relaxed);
            if picture.key {
                sent.keys.fetch_add(1, Ordering::Relaxed);
            }
            sending.send(Frame {
                kind: Kind::Picture,
                time: picture.time,
                data: picture.data.into(),
            });
        };
        let rate = (PICTURE_RATE, sides.bits);
        let most = self.settings.quality.most_size();
        match Showing::start_up_to(most, &camera, sides.start, rate, openh264, send) {
            Ok(showing) => {
                sides.showing = Some(showing);
                self.show_own(taken);
            }
            Err(error) => sides
                .problems
                .push(crate::fl!("call-camera-error", error = error)),
        }
    }
}

/// Sends the microphone named by its input device id, or the system's default, to the call from `start`, muted as `muted`, cancelling the echo of `far` where there is one, and counting its frames in `sent`.
fn open_microphone(
    calling: &InternetCalling,
    device: Option<String>,
    (start, muted): (Instant, bool),
    far: Option<FarEnd>,
    sent: Arc<Sent>,
) -> CallMicrophone {
    let sending = calling.sending();
    CallMicrophone::open(muted, move |muted| {
        Speaking::start(device.as_deref(), start, (muted, far), move |sound| {
            sent.sounds.fetch_add(1, Ordering::Relaxed);
            sending.send(Frame {
                kind: Kind::Sound,
                time: sound.time,
                data: sound.data.into(),
            });
        })
    })
}

/// The cameras calls can send, on a phone those that face the person first.
pub(crate) fn cameras() -> Vec<Camera> {
    // For a development build's test call where there is no camera.
    if !crate::paths::PRODUCTION
        && let Ok(pictures) = std::env::var("FOON_TEST_CAMERA")
    {
        return vec![Camera {
            input: "lavfi".to_owned(),
            id: pictures,
            name: "Test pictures".to_owned(),
        }];
    }
    let mut cameras = scramble_media::capture::cameras();
    if super::phone::one_window() {
        cameras.sort_by_key(|camera| !camera.is_front());
    }
    cameras
}

/// The camera named by its capture id, or the first listed.
fn internet_camera(id: Option<&str>) -> Option<Camera> {
    let cameras = cameras();
    id.and_then(|id| cameras.iter().find(|camera| camera.id == id))
        .or(cameras.first())
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phone_given_up_again_and_again_asks_ever_later() {
        let waits: Vec<_> = (1..9).map(|gone| next_token(gone).as_secs()).collect();
        assert!(waits.is_sorted());
        assert_eq!((waits[2], waits[3], waits[7]), (0, 30, 60 * 60));
    }

    #[test]
    fn a_new_link_has_as_long_left_as_was_picked() {
        for late in [0, 1, 20] {
            assert_eq!(left(60 * 60 + late), Left::Hours(1));
            assert_eq!(left(24 * 60 * 60 + late), Left::Hours(24));
            assert_eq!(left(7 * 24 * 60 * 60 + late), Left::Days(7));
        }
        assert_eq!(left(59 * 60), Left::Minutes(59));
        assert_eq!(left(1), Left::Minutes(1));
    }

    #[test]
    fn key_pictures_are_found_by_their_units() {
        let idr = [0, 0, 0, 1, 0x67, 1, 2, 0, 0, 1, 0x68, 3, 0, 0, 1, 0x65, 4];
        let other = [0, 0, 0, 1, 0x41, 9, 9, 9];
        assert!(h264_key(&idr));
        assert!(!h264_key(&other));
        assert!(!h264_key(&[]));
    }

    const KEY: [u8; 9] = [0, 0, 0, 1, 0x67, 1, 0, 0, 1];
    const OTHER: [u8; 6] = [0, 0, 0, 1, 0x41, 9];

    #[test]
    fn pictures_wait_for_a_key_one_at_the_start_and_after_a_loss() {
        let (to, shown) = mpsc::sync_channel(PICTURES_WAITING);
        let seen = Arc::new(Mutex::new(None));
        let mut route = PictureRoute::new(to, seen.clone(), Instant::now());
        let sending = Sending::default();
        route.came(&OTHER, true, &sending);
        assert!(
            shown.try_recv().is_err(),
            "none before the first key picture"
        );
        assert!(seen.lock().unwrap().is_none());
        route.came(&KEY, true, &sending);
        route.came(&OTHER, true, &sending);
        let keys: Vec<bool> = shown
            .try_iter()
            .map(|item| matches!(item, LiveItem::Coded(picture) if picture.key))
            .collect();
        assert_eq!(keys, [true, false]);
        assert!(seen.lock().unwrap().is_some());
        // One lost before this one: those after wait for a key picture.
        route.came(&OTHER, false, &sending);
        route.came(&OTHER, true, &sending);
        assert!(shown.try_recv().is_err());
        route.came(&KEY, false, &sending);
        assert_eq!(shown.try_iter().count(), 1);
        assert_eq!((route.shown, route.passed), (3, 3));
    }

    #[test]
    fn a_full_window_drops_pictures_until_a_key_one() {
        let (to, shown) = mpsc::sync_channel(1);
        let mut route = PictureRoute::new(to, Arc::new(Mutex::new(None)), Instant::now());
        let sending = Sending::default();
        route.came(&KEY, true, &sending);
        route.came(&OTHER, true, &sending);
        assert!(route.want_key, "the second found no room");
        assert_eq!(shown.try_iter().count(), 1);
        route.came(&OTHER, true, &sending);
        assert!(shown.try_recv().is_err());
        let asked = route.asked;
        assert!(asked.is_some(), "it asked for a key picture");
        route.came(&KEY, true, &sending);
        assert_eq!(shown.try_iter().count(), 1);
        // Crowded again within the second: it waits for a key, but doesn't ask again yet.
        route.came(&KEY, true, &sending);
        route.came(&OTHER, true, &sending);
        route.came(&OTHER, true, &sending);
        assert!(route.want_key);
        assert_eq!(route.asked, asked);
        assert_eq!(route.crowded, 2);
    }

    #[test]
    fn pictures_take_their_share_but_never_too_little() {
        assert_eq!(picture_bits(1_032_000), 850_000);
        assert_eq!(picture_bits(100_000), LEAST_BITS);
        assert_eq!(picture_bits(0), LEAST_BITS);
    }

    #[test]
    fn a_microphone_opens_without_holding_the_call_up() {
        let (go, wait) = mpsc::channel::<()>();
        let microphone = CallMicrophone::open(false, move |_| {
            let _ = wait.recv();
            Err("no microphone".to_owned())
        });
        microphone.set_muted(true);
        assert_eq!(microphone.problem(), None, "it's still opening");
        go.send(()).unwrap();
        let waited = Instant::now();
        while microphone.problem().is_none() && waited.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(microphone.problem().as_deref(), Some("no microphone"));
        assert!(microphone.held.lock().unwrap().muted);
    }
}
