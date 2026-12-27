//! Calls between computers on an AVB network, as tsLAN's AV Calling
//! Profile describes them: one to one, found, rung and answered with
//! AECP vendor unique messages under Scramble Tools' protocol ID, and
//! carried by each computer's own call streams, which avb-media runs:
//! avb-endpointd's on Linux, and on a Mac the entity avb-media runs there.
//!
//! The calls run as an extension on avb-media's network thread
//! ([`start`]). They find the computers that take calls and ring one, or
//! are rung (`call`); once a call is answered, or a callee's preview of it
//! runs, they bind this computer's video and Call inputs to the other
//! side's outputs, and tell this computer's call streams that a call is
//! under way, muted or not, as a caller's preview does too; and
//! they line the call's sound and pictures up at this end (`sync`). The
//! app follows them through [`Calling`].

mod call;
mod sync;

use std::any::Any;
use std::io;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use atdecc::descriptor::DescriptorType;
use atdecc::stream_format::StreamFormat;
use atdecc::{EntityId, MacAddress};
use avb_media::extension::{Context, End, Extension, Latency, LiveCall, Ringing};
use avb_media::{CALL_STREAM, Config, Network, Watching};

pub use call::{Call, Callable, Ended, Media, NAME_MOST, Phase, Preview, Rung, mac_of, name_shown};

use call::Calls;
use sync::Lining;

/// How often the calls' timers and this computer's streams are looked at,
/// at most, when no call message came.
const CALL_TURN: Duration = Duration::from_millis(50);

/// The calls as the app shows them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// The computers that take calls, while a list of them shows.
    pub callable: Vec<Callable>,
    /// The call under way, or the last until it is let go.
    pub call: Option<Call>,
}

/// What the app and the network's thread share.
#[derive(Default)]
struct Shared {
    snapshot: Mutex<Snapshot>,
    /// How much later than due a call's pictures show, in nanoseconds,
    /// as the call lines up with its sound.
    hold: Arc<AtomicU64>,
}

/// Starts avb-media's network on `config`'s interface with calls taken
/// as its call name, calling `changed` from its thread whenever the
/// network's snapshot or the calls' change.
pub fn start(
    config: Config,
    changed: impl Fn() + Send + 'static,
) -> io::Result<(Network, Calling)> {
    let shared = Arc::new(Shared::default());
    let extension = Running::new(config.call_name.clone(), shared.clone());
    let network = Network::start_with(config, Some(Box::new(extension)), changed)?;
    let calling = Calling {
        sender: network.extension(),
        interface: network.interface().to_owned(),
        shared,
    };
    Ok((network, calling))
}

/// The calls, for the app: what it asks of them, and how they stand.
pub struct Calling {
    sender: avb_media::extension::Sender,
    interface: String,
    shared: Arc<Shared>,
}

impl Calling {
    pub fn snapshot(&self) -> Snapshot {
        self.shared
            .snapshot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Asks which computers take calls while `listing`, for the snapshot
    /// to list them.
    pub fn list_callable(&self, listing: bool) {
        self.sender.send(Input::List(listing));
    }

    /// Rings the computer of this entity, as the snapshot lists it,
    /// letting the callee see and hear this side while it rings where
    /// `preview`.
    pub fn ring(&self, entity: EntityId, preview: bool) {
        self.sender.send(Input::Ring(entity, preview));
    }

    /// The person lets the callee of the call rung from here see and hear this side while it rings, or no longer.
    pub fn permit_preview(&self, permit: bool) {
        self.sender.send(Input::PermitPreview(permit));
    }

    /// The computers, by their entities, whose calls show and play their caller here while they ring.
    pub fn preview_from(&self, computers: Vec<EntityId>) {
        self.sender.send(Input::PreviewFrom(computers));
    }

    /// avb-endpointd woke the app for a ring: it rings here, where it came
    /// on this interface.
    pub fn rung(&self, rung: Rung) {
        if rung.interface == self.interface {
            self.sender.send(Input::Rung(rung));
        }
    }

    /// Accepts or declines the call ringing here.
    pub fn answer(&self, accept: bool) {
        self.sender.send(Input::Answer(accept));
    }

    /// Ends the call from this side.
    pub fn leave(&self) {
        self.sender.send(Input::Leave);
    }

    /// Lets the ended call go.
    pub fn dismiss(&self) {
        self.sender.send(Input::Dismiss);
    }

    /// Mutes this side of the call, or lets it be heard again: this
    /// computer's Call output sends silence meanwhile, as it does outside
    /// a call.
    pub fn mute(&self, muted: bool) {
        self.sender.send(Input::Mute(muted));
    }

    /// Sends this side's pictures `latency` after capture in the call
    /// under way, as its camera needs to take, code and send them, and
    /// has its video output state it (AV Calling §2.4). The first a call
    /// is told holds until it ends, so the latency is constant for the
    /// life of the pictures' stream (Basic Video §4).
    pub fn set_picture_latency(&self, latency: Duration) {
        self.sender.send(Input::PictureLatency(latency, false));
    }

    /// Sends this side's pictures `latency` after capture from now on, in
    /// place of what the call was told before: for a stream of pictures
    /// started over in another format, whose life begins again.
    pub fn restart_picture_latency(&self, latency: Duration) {
        self.sender.send(Input::PictureLatency(latency, true));
    }

    /// Watches the other side's video in a call, its pictures held back as
    /// the call lines them up with its sound.
    pub fn watch_video(&self, network: &Network, talker: End) -> Watching {
        network.watch_video_held(talker, self.shared.hold.clone())
    }
}

/// What the app asks.
enum Input {
    List(bool),
    Ring(EntityId, bool),
    PermitPreview(bool),
    PreviewFrom(Vec<EntityId>),
    Rung(Rung),
    Answer(bool),
    Leave,
    Dismiss,
    Mute(bool),
    /// A latency for the pictures, and whether it starts their stream over.
    PictureLatency(Duration, bool),
}

/// The calls on the network's thread.
struct Running {
    /// The name it calls as, while calls are on.
    name: Option<String>,
    /// The calls, once the thread has started, on its controller's ID.
    calls: Option<Calls>,
    shared: Arc<Shared>,
    /// What the app was last shown.
    shown: Snapshot,
    /// The call this computer's inputs were bound for, and those inputs,
    /// to unbind as it ends.
    bound: Option<(u64, Vec<End>)>,
    /// Whether the Call input was looked at for a call that ended
    /// without letting it go, as the app stopped in one: once, as its
    /// binding is first read, or as a call is under way.
    left_checked: bool,
    /// When the calls were last looked at, and whether a call message
    /// came since.
    calls_at: Option<Duration>,
    heard: bool,
    /// Whether the person muted the call here.
    muted: bool,
    /// The call this computer's streams were last told is under way.
    live: Option<LiveCall>,
    /// How the call's sound and pictures line up at this end.
    lining: Lining,
    /// The latency this side's pictures go with in the call, as the app
    /// asked, and the offset this computer's video output was last told.
    picture_latency: Option<Duration>,
    offset: Option<Duration>,
}

impl Running {
    fn new(name: Option<String>, shared: Arc<Shared>) -> Self {
        let lining = Lining::new(shared.hold.clone());
        Running {
            name,
            calls: None,
            shared,
            shown: Snapshot::default(),
            bound: None,
            left_checked: false,
            calls_at: None,
            heard: false,
            muted: false,
            live: None,
            lining,
            picture_latency: None,
            offset: None,
        }
    }

    /// The call whose other side this side hears and sees: under way, or
    /// ringing here with its preview running.
    fn heard_call(&self) -> Option<Call> {
        self.calls.as_ref()?.call().filter(|call| {
            call.phase == Phase::InCall
                || (call.phase == Phase::Incoming && call.preview == Preview::Running)
        })
    }

    /// The call this side sends in: under way, or rung from here with its
    /// preview running.
    fn sent_call(&self) -> Option<Call> {
        self.calls.as_ref()?.call().filter(|call| {
            call.phase == Phase::InCall
                || (call.outgoing
                    && call.phase == Phase::Ringing
                    && call.preview == Preview::Running)
        })
    }

    /// Tells this computer's call streams how the call stands, where that
    /// changed. A callee's preview holds it muted, as it sends nothing yet,
    /// while its Call input takes the caller's sound.
    fn follow_live(&mut self, cx: &mut Context<'_>) {
        let live = self
            .sent_call()
            .map(|call| LiveCall {
                id: call.id,
                muted: self.muted,
            })
            .or_else(|| {
                self.heard_call().map(|call| LiveCall {
                    id: call.id,
                    muted: true,
                })
            });
        if live != self.live {
            self.live = live;
            cx.set_call(live);
        }
    }

    /// Binds this computer's Call and video inputs to the other side's
    /// outputs once a call is answered, or its preview runs here, each in
    /// the format the other side sends, and unbinds them as the call
    /// ends. The Call input goes first, as it tells the video apart as the
    /// call's.
    fn follow_call(&mut self, cx: &mut Context<'_>) {
        let live = self
            .heard_call()
            .and_then(|call| Some((call.id, call.peer?)));
        if let Some((bound_for, _)) = &self.bound
            && live.is_none_or(|(id, _)| id != *bound_for)
            && let Some((_, inputs)) = self.bound.take()
        {
            for input in inputs {
                cx.disconnect(input);
            }
        }
        let Some((id, peer)) = live else {
            self.undo_left_call(cx);
            return;
        };
        self.left_checked = true;
        if self.bound.is_some() {
            return;
        }
        let Some(own) = cx.call_entity() else {
            return;
        };
        let video_input = own_video_input(cx);
        let audio_input = own_stream(cx, true, |name, _, formats| call_sound(name, formats));
        let mut inputs = Vec::new();
        for (talker, input) in [(peer.audio, audio_input), (peer.video, video_input)] {
            if let (Some((output, format)), Some((input, _))) = (talker, input) {
                cx.connect((peer.entity, output), (own, input), Some(format));
                inputs.push((own, input));
            }
        }
        self.bound = Some((id, inputs));
    }

    /// Unbinds what a call left bound, as the app stopped in it before it
    /// could: the video input where it is bound to the same side, then
    /// the Call input, which tells the video apart as the call's until
    /// both are let go. Looked at once, as the Call input's binding is
    /// first read with no call under way, as only a call binds it.
    fn undo_left_call(&mut self, cx: &mut Context<'_>) {
        if self.left_checked {
            return;
        }
        let (Some(own), Some((call_input, _))) = (
            cx.call_entity(),
            own_stream(cx, true, |name, _, formats| call_sound(name, formats)),
        ) else {
            return;
        };
        let video_input = own_video_input(cx).map(|(index, _)| index);
        let Some(model) = cx.controller().model(own) else {
            return;
        };
        let binding = |input: u16| {
            model
                .binding(input)
                .map(atdecc::model::Binding::talker_stream)
        };
        let Some(inputs) = left_by_call(
            (call_input, binding(call_input)),
            video_input.map(|input| (input, binding(input).flatten())),
        ) else {
            return;
        };
        self.left_checked = true;
        for input in inputs {
            cx.disconnect((own, input));
        }
    }

    /// Lines the call's sound and pictures up at this end, by the delays
    /// the other side states, once its sound settles; sends this side's
    /// pictures at the latency the app asked; and lets both go as the
    /// call ends.
    fn line_up(&mut self, cx: &mut Context<'_>) {
        let peer = self.heard_call().map(|call| call.peer);
        let in_call = peer.is_some();
        let peer = peer.flatten();
        let (_, playout) = cx.call_sound_timing();
        let showing = peer
            .and_then(|peer| peer.video)
            .map_or(sync::SHOWING, |(_, format)| sync::showing(format));
        let stated = peer.and_then(|peer| stated(cx, peer));
        if let Some(least) = self
            .lining
            .turn(cx.since(), in_call, playout, stated, showing)
        {
            cx.set_call_least_delay(least);
        }
        if self.sent_call().is_none() {
            self.picture_latency = None;
        }
        if self.picture_latency != self.offset {
            self.offset = self.picture_latency;
            cx.set_video_offset(self.offset);
        }
    }
}

impl Extension for Running {
    fn previews(&self) -> bool {
        true
    }

    fn start(&mut self, cx: &mut Context<'_>) {
        self.calls = Some(Calls::new(cx.controller_id(), self.name.clone()));
    }

    fn heard(&mut self, cx: &mut Context<'_>, source: MacAddress, bytes: &[u8]) -> bool {
        let Some(calls) = &mut self.calls else {
            return false;
        };
        if !calls.heard(cx.since(), source, bytes) {
            return false;
        }
        self.heard = true;
        self.follow_live(cx);
        true
    }

    fn input(&mut self, cx: &mut Context<'_>, input: Box<dyn Any + Send>) {
        let (Ok(input), Some(calls)) = (input.downcast::<Input>(), &mut self.calls) else {
            return;
        };
        self.heard = true;
        let since = cx.since();
        match *input {
            Input::List(listing) => calls.list(listing),
            Input::Ring(entity, preview) => {
                if let Some(mac) = cx.controller().entity(entity).map(|found| found.mac) {
                    calls.ring(since, entity, mac, preview);
                }
            }
            Input::PermitPreview(permit) => calls.permit_preview(permit),
            Input::PreviewFrom(computers) => calls.set_previewed(computers),
            Input::Rung(rung) => calls.rung(
                since,
                rung.caller,
                rung.mac,
                rung.call,
                &rung.name,
                rung.flags,
            ),
            Input::Answer(accept) => calls.answer(since, accept),
            Input::Leave => calls.leave(since),
            Input::Dismiss => calls.dismiss(),
            Input::Mute(muted) => self.muted = muted,
            // One told as a call ends is not kept for the next.
            // The first a call is told holds for the call, so its pictures' latency is constant for the life of their stream (BV-15).
            Input::PictureLatency(latency, again) => {
                if self.sent_call().is_some() && (again || self.picture_latency.is_none()) {
                    self.picture_latency = Some(latency);
                }
            }
        }
        self.follow_live(cx);
    }

    fn rung(&mut self, cx: &mut Context<'_>, ringing: Ringing) {
        let Some(calls) = &mut self.calls else {
            return;
        };
        self.heard = true;
        calls.rung(
            cx.since(),
            ringing.caller,
            ringing.mac,
            ringing.call,
            &ringing.name,
            ringing.flags.0,
        );
        self.follow_live(cx);
    }

    fn turn(&mut self, cx: &mut Context<'_>) -> bool {
        // The call's sound and pictures line up once its sound settles.
        self.line_up(cx);
        let since = cx.since();
        let due = self.heard || self.calls_at.is_none_or(|at| since >= at + CALL_TURN);
        if !due || !self.calls.as_ref().is_some_and(Calls::on) {
            return false;
        }
        self.calls_at = Some(since);
        self.heard = false;
        let candidates = call_candidates(cx);
        let own = own_media(cx);
        if let Some(calls) = &mut self.calls {
            calls.set_own(own);
            calls.turn(since, &candidates);
        }
        self.follow_call(cx);
        self.follow_live(cx);
        self.snapshot() != self.shown
    }

    fn drain(&mut self) -> Vec<(MacAddress, Vec<u8>)> {
        self.calls.as_mut().map(Calls::drain).unwrap_or_default()
    }

    fn publish(&mut self) -> bool {
        let snapshot = self.snapshot();
        if snapshot == self.shown {
            return false;
        }
        self.shown = snapshot.clone();
        *self
            .shared
            .snapshot
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = snapshot;
        true
    }

    fn stop(&mut self, cx: &mut Context<'_>) {
        if let Some(calls) = &mut self.calls
            && calls.on()
        {
            calls.leave(cx.since());
        }
    }
}

impl Running {
    fn snapshot(&self) -> Snapshot {
        self.calls
            .as_ref()
            .map(|calls| Snapshot {
                callable: calls.callable(),
                call: calls.call(),
            })
            .unwrap_or_default()
    }
}

/// One of this computer's call entity's streams, by the controller's
/// model of it: an input or an output, the first `pick` takes.
fn own_stream(
    cx: &Context<'_>,
    input: bool,
    pick: impl Fn(&str, StreamFormat, &[StreamFormat]) -> bool,
) -> Option<(u16, StreamFormat)> {
    let own = cx.call_entity()?;
    let model = cx.controller().model(own)?;
    let descriptor_type = if input {
        DescriptorType::STREAM_INPUT
    } else {
        DescriptorType::STREAM_OUTPUT
    };
    model
        .streams(input)
        .filter(|stream| !stream.is_media_clock())
        .find(|stream| {
            let name = model
                .name_of(descriptor_type, stream.index)
                .unwrap_or_default();
            let formats: Vec<StreamFormat> = stream.formats().collect();
            pick(name, stream.current_format, &formats)
        })
        .map(|stream| (stream.index, stream.current_format))
}

/// This computer's streams for a call: its video output, where it has
/// one, and its Call sound output, as avb-endpointd names it.
fn own_media(cx: &Context<'_>) -> Option<Media> {
    let entity = cx.call_entity()?;
    let video = own_stream(cx, false, |_, format, _| call_video(format));
    let audio = own_stream(cx, false, |name, _, formats| call_sound(name, formats));
    Some(Media {
        entity,
        video,
        audio,
    })
}

/// The delays from capture `peer` states for its Call sound and its video,
/// once both are read: an output it has none of, or states nothing for,
/// counts as none (AV Calling §2.4).
fn stated(cx: &mut Context<'_>, peer: Media) -> Option<sync::Stated> {
    let mut read = |output: Option<(u16, StreamFormat)>| match output {
        None => Some(Duration::ZERO),
        Some((index, _)) => match cx.path_latency((peer.entity, index)) {
            Latency::Reading => None,
            Latency::Stated(latency) => Some(latency),
            Latency::NotStated => Some(Duration::ZERO),
        },
    };
    let sound = read(peer.audio);
    let pictures = read(peer.video);
    Some(sync::Stated {
        sound: sound?,
        pictures: pictures?,
    })
}

/// Whether one of this computer's streams, named `name` and offering `formats`, is its Call sound: by the name it starts with, or, where a controller gave it another, as the one that offers sound in SR class B alone.
fn call_sound(name: &str, formats: &[StreamFormat]) -> bool {
    let class_b_sound = |format: &StreamFormat| format.is_class_b() && !format.is_video();
    name == CALL_STREAM || (!formats.is_empty() && formats.iter().all(class_b_sound))
}

/// Whether a call's pictures may go in `format`: MJPEG, H.264 or raw video.
fn call_video(format: StreamFormat) -> bool {
    avb_media::video_format(format).is_some() || avb_media::raw_format(format).is_some()
}

/// This computer's stream input of video, and its format.
fn own_video_input(cx: &Context<'_>) -> Option<(u16, StreamFormat)> {
    own_stream(cx, true, |_, format, formats| {
        std::iter::once(format)
            .chain(formats.iter().copied())
            .any(call_video)
    })
}

/// The entities that may take calls: Scramble Tools' on other
/// computers, and where each is.
fn call_candidates(cx: &Context<'_>) -> Vec<(EntityId, MacAddress)> {
    cx.controller()
        .entities()
        .filter(|entity| {
            entity.mac != cx.mac() && avb_media::may_take_calls(entity.adp.entity_model_id)
        })
        .map(|entity| (entity.entity_id(), entity.mac))
        .collect()
}

/// The inputs a call left bound on this computer, in the order to let
/// them go, by what its Call input is bound to, none until that is read:
/// the video input where it is bound to the same side, then the Call
/// input where it is bound.
fn left_by_call(
    call_input: (u16, Option<Option<End>>),
    video_input: Option<(u16, Option<End>)>,
) -> Option<Vec<u16>> {
    let (call_index, call_bound) = call_input;
    let Some((peer, _)) = call_bound? else {
        return Some(Vec::new());
    };
    let video = video_input
        .filter(|(_, bound)| bound.is_some_and(|(talker, _)| talker == peer))
        .map(|(index, _)| index);
    Some(video.into_iter().chain([call_index]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A call's binding left on the Call input is undone, with the video
    /// input's to the same side, once the Call input is read; nothing
    /// else.
    #[test]
    fn a_call_left_bound_is_undone_once_read() {
        let mac = EntityId(0xd011_e5ff_7097_f544);
        let esp = EntityId(0x8c1f_6436_c170_0000);
        let video = |bound| Some((4, bound));
        // Not read yet: looked at again.
        assert_eq!(left_by_call((2, None), video(Some((mac, 0)))), None);
        // No call left: nothing to undo.
        assert_eq!(
            left_by_call((2, Some(None)), video(Some((mac, 0)))),
            Some(vec![])
        );
        // A call's: both, the video bound to the same side first.
        assert_eq!(
            left_by_call((2, Some(Some((mac, 1)))), video(Some((mac, 0)))),
            Some(vec![4, 2])
        );
        // The video bound elsewhere, by Connect, stays.
        assert_eq!(
            left_by_call((2, Some(Some((mac, 1)))), video(Some((esp, 0)))),
            Some(vec![2])
        );
        assert_eq!(left_by_call((2, Some(Some((mac, 1)))), None), Some(vec![2]));
    }

    /// A Call stream a controller renamed is still a call's, and no other stream is, as avb-endpointd's and a Mac's entity offer them.
    #[test]
    fn the_call_sound_is_found_whatever_its_name() {
        // AAF at 48 kHz in stereo, a frame each 250 and each 125 microseconds.
        let class_b = [
            StreamFormat(0x0205_0220_0080_c000),
            StreamFormat(0x0205_0318_0080_c000),
        ];
        let class_a = StreamFormat(0x0205_0220_0080_6000);
        assert!(class_b.iter().all(|format| format.is_class_b()) && !class_a.is_class_b());
        assert!(call_sound(CALL_STREAM, &[]), "by name, its formats unread");
        assert!(call_sound("Front desk", &class_b));
        // A stream in class B that offers class A too, as Playback.
        assert!(!call_sound("Playback", &[class_b[0], class_a]));
        assert!(!call_sound("Playback", &[]));
        assert!(!call_sound(
            "Video",
            &[avb_media::video::cvf::h264_format()]
        ));
    }

    #[test]
    fn calls_carry_mjpeg_h264_and_raw_video() {
        use avb_media::video::{cvf, rvf};
        assert!(call_video(cvf::mjpeg_format(1, 1280, 720)));
        assert!(call_video(cvf::h264_format()));
        assert!(call_video(rvf::basic_format(
            320,
            240,
            rvf::rate_code(30).expect("30 a second has a code")
        )));
        assert!(!call_video(StreamFormat(0x0205_0222_0060_0000)));
    }
}
