//! Calls with the other computers on the AVB network, and over the internet: a call's window, its pictures, and the ring.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use avb_media::EntityId;
use iced::{Point, Size, Task, window};
use scramble_media::{LiveVideo, Options, Player, Source};
use tslan_av_calling::{Ended, Phase, Rung};

use super::{Content, Foon, Message};
use crate::External;
use scramble_media_view::Screen;

/// How often foon looks for avb-endpointd's self view in a call until it has it.
#[cfg(target_os = "linux")]
const SELF_VIEW_LOOK: Duration = Duration::from_secs(2);

/// How long a call's window shows how the call ended before it closes.
const ENDED_SHOWN: Duration = Duration::from_secs(4);

/// The size a call's window opens at.
const CALL_WINDOW: Size = Size::new(720.0, 480.0);

/// How long the other side's pictures may stop before the window takes
/// its camera to be off and shows its name rather than its last picture.
const PICTURES_STOPPED: Duration = Duration::from_secs(1);

/// What the call's window asks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CallAction {
    Accept,
    Decline,
    /// Cancels the ring, or hangs up.
    Leave,
    /// Closes the window of a call that ended.
    Close,
    /// Mutes this side, or lets it be heard again.
    ToggleMute,
    /// Turns this side's camera off, or on again.
    ToggleCamera,
    /// For a call made here, lets the other side see and hear this side while it rings, or stops it.
    PermitPreview(bool),
    /// This side's picture is grabbed, moved to a point in the window, or
    /// let go, to settle in the corner nearest.
    DragStart,
    DragMove(Point),
    DragEnd,
    /// The pointer left the window, which hides floating buttons.
    PointerLeft,
    /// The pointer is over the buttons, which keeps them shown, or left them.
    OverControls(bool),
}

/// Where this side's own picture sits in the call's window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

impl Corner {
    /// The corner nearest `point` in a window `size` big.
    fn nearest(point: Point, size: Size) -> Corner {
        match (point.x < size.width / 2.0, point.y < size.height / 2.0) {
            (true, true) => Corner::TopLeft,
            (false, true) => Corner::TopRight,
            (true, false) => Corner::BottomLeft,
            (false, false) => Corner::BottomRight,
        }
    }
}

/// A picture the call's window shows: the other side's camera, or this
/// side's own.
pub(crate) struct Shown {
    pub(crate) player: Player,
    pub(crate) screen: Screen,
    /// The other side's video output it shows, for the other side's.
    talker: Option<(EntityId, u16)>,
    /// When the last of the other side's pictures came, for the other
    /// side's.
    seen: Option<Arc<Mutex<Option<Instant>>>>,
    /// When an AVB call's picture stream was bound, from which a second with no picture shows its camera off.
    bound: Option<Instant>,
}

/// How the other side's camera stands, as the call's window shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Pictures {
    /// None has come yet.
    Awaited,
    /// They come, the last within `PICTURES_STOPPED`.
    Coming,
    /// They came and stopped, as its camera went off.
    Stopped,
}

impl Pictures {
    /// How they stand at `now`, the last having come at `last`, the stream bound at `bound`: a
    /// bound stream with no picture for `PICTURES_STOPPED` is a camera off, as AV Calling §2.5 has it.
    fn at(last: Option<Instant>, bound: Option<Instant>, now: Instant) -> Pictures {
        let fresh = |since: Instant| now.saturating_duration_since(since) < PICTURES_STOPPED;
        match (last, bound) {
            (Some(last), _) if fresh(last) => Pictures::Coming,
            (Some(_), _) => Pictures::Stopped,
            (None, Some(bound)) if !fresh(bound) => Pictures::Stopped,
            (None, _) => Pictures::Awaited,
        }
    }
}

impl Shown {
    /// How the other side's pictures stand, for the other side's.
    pub(crate) fn pictures(&self) -> Pictures {
        let last = self
            .seen
            .as_ref()
            .and_then(|seen| *seen.lock().unwrap_or_else(PoisonError::into_inner));
        Pictures::at(last, self.bound, Instant::now())
    }
}

/// The pictures of the call's window, and where this side's sits.
#[derive(Default)]
pub(crate) struct CallMedia {
    pub(crate) remote: Option<Shown>,
    pub(crate) own: Option<Shown>,
    pub(crate) corner: Corner,
    /// While this side's picture is dragged, where the pointer last was.
    pub(crate) dragging: Option<Option<Point>>,
    /// When the pointer last moved over the window, or the pictures first
    /// showed, for floating buttons.
    moved: Option<Instant>,
    /// The pointer is outside the window, or over the buttons.
    outside: bool,
    over_controls: bool,
}

impl CallMedia {
    pub(crate) fn shows_pictures(&self) -> bool {
        self.remote.is_some() || self.own.is_some()
    }

    /// Starts the floating buttons' wait once the pictures show, as their ticks do.
    pub(crate) fn start_resting(&mut self) {
        self.moved.get_or_insert_with(Instant::now);
    }

    /// Whether floating buttons show: while the pointer is on them, or moved over the window within `delay`.
    pub(crate) fn controls_shown(&self, delay: Duration) -> bool {
        if !self.shows_pictures() || self.over_controls {
            return true;
        }
        !self.outside && self.moved.is_none_or(|moved| moved.elapsed() < delay)
    }

    /// Notes the pointer's moves over the window and its leaving, for floating buttons.
    fn pointer(&mut self, action: CallAction) {
        // A finger that lifts leaves the window, and any touch shows the buttons.
        if super::phone::one_window() {
            self.moved = Some(Instant::now());
            self.over_controls = match action {
                CallAction::OverControls(over) => over && !super::phone::on_phone(),
                CallAction::PointerLeft => false,
                _ => self.over_controls,
            };
            return;
        }
        match action {
            CallAction::DragMove(_) => {
                self.moved = Some(Instant::now());
                self.outside = false;
            }
            CallAction::PointerLeft => {
                self.outside = true;
                self.over_controls = false;
            }
            CallAction::OverControls(over) => self.over_controls = over,
            _ => {}
        }
    }
}

impl Foon {
    /// The window showing the call, where one does.
    pub(crate) fn call_window(&self) -> Option<window::Id> {
        self.windows
            .iter()
            .find(|(_, window)| matches!(window.content, Content::Call(_)))
            .map(|(id, _)| *id)
    }

    /// The name calls show this computer by.
    pub(crate) fn call_name(&self) -> String {
        name_of(&self.settings)
    }

    /// Rings the computer of `entity`, as the Call menu lists it, with a
    /// preview where the switch lets one; the switch is off again for the
    /// next call.
    pub(crate) fn ring_computer(&mut self, entity: EntityId) {
        let preview = std::mem::take(&mut self.avb_preview);
        if let Some(calling) = &self.calling {
            calling.ring(entity, preview);
        }
    }

    /// The computers whose AVB calls show and play their caller here while they ring.
    pub(crate) fn previewed_computers(&self) -> Vec<EntityId> {
        self.settings
            .previewed()
            .into_iter()
            .map(EntityId)
            .collect()
    }

    /// avb-endpointd woke foon for a ring, saying who rings as the bus's
    /// parameter does, with the Ring's `flags`.
    pub(crate) fn rung(&mut self, parameter: &str, flags: u8) {
        // One call at a time: an internet call under way keeps the AVB ring out.
        if !self.settings.calls || self.internet_under_way() {
            return;
        }
        let Some(mut rung) = Rung::parse(parameter) else {
            eprintln!("foon: a ring foon could not read: {parameter:?}");
            return;
        };
        rung.flags = flags;
        if let Some(calling) = &self.calling {
            calling.rung(rung);
        }
    }

    pub(crate) fn call_action(&mut self, action: CallAction) -> Task<Message> {
        if let Some(media) = self.call_media_mut() {
            media.pointer(action);
            match action {
                CallAction::DragStart => media.dragging = Some(None),
                CallAction::DragMove(point) if media.dragging.is_some() => {
                    media.dragging = Some(Some(point));
                }
                _ => {}
            }
        }
        if action == CallAction::DragEnd {
            let size = self
                .call_window()
                .and_then(|id| self.windows.get(&id))
                .map(|window| window.size);
            if let (Some(size), Some(media)) = (size, self.call_media_mut())
                && let Some(dragged) = media.dragging.take()
                && let Some(point) = dragged
            {
                media.corner = Corner::nearest(point, size);
            }
        }
        if action == CallAction::Close {
            return match self.call_window() {
                Some(id) => self.close_window(id),
                None => Task::none(),
            };
        }
        if self.on_internet() {
            self.internet_call_action(action);
            return Task::none();
        }
        let Some(calling) = &self.calling else {
            return Task::none();
        };
        match action {
            CallAction::Accept => calling.answer(true),
            CallAction::Decline => calling.answer(false),
            CallAction::Leave => calling.leave(),
            CallAction::ToggleMute => {
                self.call_muted = !self.call_muted;
                calling.mute(self.call_muted);
            }
            CallAction::ToggleCamera => {
                self.call_camera_off = !self.call_camera_off;
                if let Some(media) = self.call_media_mut() {
                    media.own = None;
                }
                self.follow_call_media();
            }
            CallAction::PermitPreview(permit) => calling.permit_preview(permit),
            CallAction::Close
            | CallAction::DragStart
            | CallAction::DragMove(_)
            | CallAction::DragEnd
            | CallAction::PointerLeft
            | CallAction::OverControls(_) => {}
        }
        Task::none()
    }

    /// The pictures of the call's window, where one shows.
    pub(crate) fn call_media_mut(&mut self) -> Option<&mut CallMedia> {
        let id = self.call_window()?;
        match &mut self.windows.get_mut(&id)?.content {
            Content::Call(media) => Some(media),
            _ => None,
        }
    }

    /// What the call's window says of this computer's call sound.
    pub(crate) fn call_sound_notices(&self) -> Vec<String> {
        if self.on_internet() {
            self.internet_notices()
        } else {
            sound_notices(&self.avb_snapshot)
        }
    }

    /// The call the call's window shows: the AVB call where there is one, else the internet call.
    pub(crate) fn shown_call(&self) -> Option<tslan_av_calling::Call> {
        self.calls
            .call
            .clone()
            .or_else(|| self.internet_call().map(super::internet::as_shown))
    }

    /// Whether the call's window shows an internet call.
    pub(crate) fn on_internet(&self) -> bool {
        self.calls.call.is_none() && self.internet_call().is_some()
    }

    /// Whether an internet call rings or lasts.
    pub(crate) fn internet_under_way(&self) -> bool {
        self.internet_call()
            .is_some_and(|call| !matches!(call.phase, internet_calling::Phase::Ended(_)))
    }

    /// Whether no call rings, lasts or shows how it ended, so another may start.
    pub(crate) fn call_free(&self) -> bool {
        self.calls.call.is_none() && self.internet_call().is_none()
    }

    /// Whether the call rings with a preview running: the caller sends its camera and sound, and the other side shows and plays them.
    pub(crate) fn previewing(&self) -> bool {
        if let Some(call) = &self.calls.call {
            return call.preview == tslan_av_calling::Preview::Running
                && matches!(call.phase, Phase::Ringing | Phase::Incoming);
        }
        self.on_internet()
            && self.internet_call().is_some_and(|call| {
                call.preview == internet_calling::Preview::Running
                    && matches!(
                        call.phase,
                        internet_calling::Phase::Ringing | internet_calling::Phase::Incoming
                    )
            })
    }

    /// How the preview of the call the window shows stands.
    pub(crate) fn shown_preview(&self) -> crate::call_view::Preview {
        let (outgoing, may_permit, permits, ringing) = if let Some(call) = &self.calls.call {
            let ringing = matches!(call.phase, Phase::Calling | Phase::Ringing);
            (call.outgoing, call.may_permit, call.permits, ringing)
        } else if let Some(call) = self.internet_call().filter(|_| self.on_internet()) {
            let ringing = matches!(
                call.phase,
                internet_calling::Phase::Calling | internet_calling::Phase::Ringing
            );
            (call.outgoing, call.may_permit, call.permits, ringing)
        } else {
            return crate::call_view::Preview::default();
        };
        crate::call_view::Preview {
            switch: (outgoing && may_permit && ringing).then_some(permits),
            running: self.previewing(),
        }
    }

    /// Whether a call is answered and under way.
    pub(crate) fn in_call(&self) -> bool {
        self.shown_call()
            .is_some_and(|call| call.phase == Phase::InCall)
    }

    /// Whether this side sends in an AVB call, answered and under way or rung from here with its preview running, as the camera's sending follows.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub(crate) fn avb_sends(&self) -> bool {
        self.calls.call.as_ref().is_some_and(|call| {
            call.phase == Phase::InCall
                || (call.outgoing
                    && call.phase == Phase::Ringing
                    && call.preview == tslan_av_calling::Preview::Running)
        })
    }

    /// The other side's video output, where the call is under way, or its
    /// preview runs here, and it sends one.
    pub(crate) fn call_peer_video(&self) -> Option<(EntityId, u16)> {
        let call = self.calls.call.as_ref().filter(|call| {
            call.phase == Phase::InCall
                || (call.phase == Phase::Incoming
                    && call.preview == tslan_av_calling::Preview::Running)
        })?;
        let peer = call.peer?;
        Some((peer.entity, peer.video?.0))
    }

    /// A player for the call's window, or the mirror, of live pictures, named `name`.
    pub(super) fn call_player(&mut self, id: String, name: String, pictures: LiveVideo) -> Shown {
        let options = Options {
            hardware: self.settings.hardware_decoding,
            live_video: Some(pictures),
            // Each picture is drawn as it is ready, not at the next look.
            live_wake: Some(scramble_media::LiveWake(Arc::new(crate::redraw))),
            ..Options::default()
        };
        let player = Player::open(Source::Live { id, name }, options, move |event| {
            crate::post(External::CallPlayer(event));
        });
        Shown {
            player,
            screen: Screen::default(),
            talker: None,
            seen: None,
            bound: None,
        }
    }

    /// Shows the other side's camera and this side's own in the call's
    /// window while the call is under way, and lets them go as it ends,
    /// when this side's mute and camera come back for the next call.
    /// The call's window shows this side's own picture from `taken` from now on.
    #[cfg_attr(windows, allow(dead_code))]
    pub(crate) fn show_own(&mut self, taken: std::sync::mpsc::Receiver<scramble_media::LiveItem>) {
        self.call_preview = Some(taken);
        if let Some(media) = self.call_media_mut() {
            media.own = None;
        }
    }

    /// While this side's camera goes out in a call on Linux, its own picture comes from avb-endpointd's self view, looked for now and then until there.
    #[cfg(target_os = "linux")]
    pub(crate) fn follow_self_view(&mut self, on: bool) {
        if !on {
            self.self_view_looked = None;
            if self.self_view.take().is_some() {
                self.call_preview = None;
            }
            return;
        }
        let now = Instant::now();
        if self.self_view.is_some()
            || self
                .self_view_looked
                .is_some_and(|looked| now.saturating_duration_since(looked) < SELF_VIEW_LOOK)
        {
            return;
        }
        self.self_view_looked = Some(now);
        let Some(node) = self.offered_on.as_deref().and_then(crate::self_view::node) else {
            return;
        };
        let (previews, taken) = std::sync::mpsc::sync_channel(2);
        match crate::self_view::SelfView::open(&node, previews) {
            Ok(view) => {
                self.self_view = Some(view);
                self.show_own(taken);
                self.follow_call_media();
            }
            Err(error) => eprintln!("foon: could not show this side's own picture: {error}"),
        }
    }

    pub(crate) fn follow_call_media(&mut self) {
        if self.call_window().is_none() {
            return;
        }
        if !self.in_call() && !self.previewing() {
            if self.call_muted
                && let Some(calling) = &self.calling
            {
                calling.mute(false);
            }
            self.call_muted = false;
            self.call_camera_off = false;
            if let Some(media) = self.call_media_mut() {
                media.remote = None;
                media.own = None;
            }
            return;
        }
        if self.on_internet() {
            self.follow_internet_window();
        } else {
            self.follow_avb_window();
        }
        let wants_own = !self.call_camera_off
            && self
                .call_media_mut()
                .is_some_and(|media| media.own.is_none());
        if wants_own && let Some(previews) = self.call_preview.take() {
            let pictures =
                LiveVideo::new(Box::new(move |timeout| previews.recv_timeout(timeout).ok()));
            let own = self.call_player("call-own".into(), self.call_name(), pictures);
            if let Some(media) = self.call_media_mut() {
                media.own = Some(own);
            }
        }
    }

    /// Shows the internet call's pictures in its window, once they are there.
    fn follow_internet_window(&mut self) {
        if self
            .call_media_mut()
            .is_none_or(|media| media.remote.is_some())
        {
            return;
        }
        let Some((pictures, seen)) = self.take_internet_pictures() else {
            return;
        };
        let (id, name) = self
            .internet_call()
            .map(|call| (format!("internet-call:{}", call.id), call.name.clone()))
            .unwrap_or_default();
        let mut shown = self.call_player(id, name, pictures);
        shown.seen = Some(seen);
        if let Some(media) = self.call_media_mut() {
            media.remote = Some(shown);
        }
    }

    /// Shows the other side's video output in the AVB call's window, as it changes.
    fn follow_avb_window(&mut self) {
        let talker = self.call_peer_video();
        let shown = self
            .call_media_mut()
            .and_then(|media| media.remote.as_ref().map(|remote| remote.talker));
        if shown != Some(talker) {
            let remote = match (talker, &self.avb, &self.calling) {
                (Some(talker), Some(network), Some(calling)) => {
                    let seen = Arc::new(Mutex::new(None));
                    let noted = seen.clone();
                    let pictures = super::network::live_pictures(
                        calling.watch_video(network, talker),
                        move || {
                            *noted.lock().unwrap_or_else(PoisonError::into_inner) =
                                Some(Instant::now());
                        },
                    );
                    let name = self
                        .calls
                        .call
                        .as_ref()
                        .map(|call| call.name.clone())
                        .unwrap_or_default();
                    let mut shown =
                        self.call_player(super::network::video_id(talker), name, pictures);
                    shown.talker = Some(talker);
                    shown.seen = Some(seen);
                    shown.bound = Some(Instant::now());
                    Some(shown)
                }
                _ => None,
            };
            if let Some(media) = self.call_media_mut() {
                media.remote = remote;
            }
        }
    }

    /// The call's window closed: a call under way ends, and an ended one
    /// is let go.
    pub(crate) fn call_window_closed(&mut self) {
        self.ringer = None;
        if let Some(internet) = &self.internet
            && internet.snapshot.call.is_some()
        {
            internet.calling.leave();
            internet.calling.dismiss();
        }
        if let Some(calling) = &self.calling {
            calling.leave();
            calling.dismiss();
            if self.call_muted {
                calling.mute(false);
            }
        }
        self.call_muted = false;
        self.call_camera_off = false;
    }

    /// The ended call `id` has shown long enough: its window closes, if it
    /// still shows it.
    pub(crate) fn call_ended_shown(&mut self, id: u64) -> Task<Message> {
        let ended = self
            .shown_call()
            .is_some_and(|call| call.id == id && matches!(call.phase, Phase::Ended(_)));
        match self.call_window() {
            Some(window) if ended => self.close_window(window),
            _ => Task::none(),
        }
    }

    /// Rings while a call rings here. The ring ends before a call's microphone opens, as an iPhone's audio can hang where one stops while the other starts.
    pub(crate) fn follow_ring(&mut self) {
        // The caller's own sound takes the ring's place once its preview runs.
        let ringing = self
            .shown_call()
            .as_ref()
            .is_some_and(|call| call.phase == Phase::Incoming)
            && !self.previewing()
            && super::waking::rings_here();
        if !ringing {
            self.ringer = None;
        } else if self.ringer.is_none() {
            self.ring_sample = None;
            self.ringer = Some(scramble_media::ring::Ringer::start(
                self.settings.audio_device.clone(),
                self.settings.ring_volume(),
                self.settings.ring_tone(),
            ));
        }
    }

    /// Follows the call as avb-media or the internet calls say it stands: its window opens as
    /// a call starts and closes a while after it ends, and the ring
    /// sounds while it rings here.
    pub(crate) fn follow_call(&mut self) -> Task<Message> {
        let call = self.shown_call();
        self.follow_ring();
        let shown = self.call_window();
        let Some(call) = call else {
            return match shown {
                Some(id) => self.close_window(id),
                None => Task::none(),
            };
        };
        let ended = matches!(call.phase, Phase::Ended(_));
        match shown {
            None if ended => {
                // Over before it showed, or after its window closed.
                if self.on_internet() {
                    if let Some(internet) = &self.internet {
                        internet.calling.dismiss();
                    }
                } else if let Some(calling) = &self.calling {
                    calling.dismiss();
                }
                Task::none()
            }
            None => {
                let (id, opened) = self.new_window(CALL_WINDOW, Content::Call(Box::default()));
                Task::batch([opened, window::gain_focus(id)])
            }
            Some(_) if ended && self.call_ended != Some(call.id) => {
                self.call_ended = Some(call.id);
                // A lost call stays saying so until closed, as it may
                // have gone while nobody looked.
                if call.phase != Phase::Ended(Ended::Lost) {
                    let id = call.id;
                    std::thread::spawn(move || {
                        std::thread::sleep(ENDED_SHOWN);
                        crate::post(External::CallEndedShown(id));
                    });
                }
                self.follow_call_media();
                Task::none()
            }
            Some(_) => {
                self.follow_call_media();
                Task::none()
            }
        }
    }

    /// Has the calls find the computers that take them while a list of them shows.
    pub(crate) fn list_callable(&mut self) {
        let Some(calling) = &self.calling else {
            return;
        };
        let listing = self.tray.is_some()
            || self
                .testing
                .as_ref()
                .is_some_and(super::test_call::Testing::looking)
            || self
                .windows
                .values()
                .any(|window| matches!(window.content, Content::Home));
        if listing != self.call_listing {
            calling.list_callable(listing);
            self.call_listing = listing;
        }
    }
}

/// What the call's window says of this computer's call sound that can't
/// reach its devices, as `snapshot` has it: the microphone, whose silence
/// the other side hears, and the speakers, which play nothing of the
/// call; and to install pipewire-alsa, where that is why. Then a
/// microphone that sends only silence, though not muted here.
fn sound_notices(snapshot: &avb_media::Snapshot) -> Vec<String> {
    let mut notices: Vec<String> = snapshot
        .audio_errors
        .iter()
        .filter(|kept| kept.call)
        .map(|kept| {
            let error = kept.error.clone();
            if kept.output {
                crate::fl!("call-microphone-error", error = error)
            } else {
                crate::fl!("call-speakers-error", error = error)
            }
        })
        .collect();
    if !notices.is_empty() && snapshot.pipewire_alsa_missing {
        notices.push(crate::fl!("avb-pipewire-alsa"));
    }
    if snapshot.call_mic_silent {
        notices.push(crate::fl!("call-microphone-silent"));
    }
    notices
}

/// The name calls show this computer by, as `settings` have it.
pub(crate) fn name_of(settings: &crate::settings::Settings) -> String {
    if settings.call_name.trim().is_empty() {
        return tslan_av_calling::name_shown(&super::phone::device_name());
    }
    tslan_av_calling::name_shown(&settings.call_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_sound_kept_from_its_devices_is_told_with_pipewire_alsa() {
        let kept = |output: bool, call: bool| avb_media::AudioError {
            stream: if call { "Call" } else { "Listen" }.into(),
            output,
            call,
            error: "gone".into(),
        };
        let mut snapshot = avb_media::Snapshot {
            audio_errors: vec![kept(true, true), kept(false, true), kept(false, false)],
            ..avb_media::Snapshot::default()
        };
        let notices = sound_notices(&snapshot);
        assert_eq!(notices.len(), 2, "the call's streams alone: {notices:?}");
        assert!(notices.iter().all(|notice| notice.contains("gone")));
        snapshot.pipewire_alsa_missing = true;
        let notices = sound_notices(&snapshot);
        assert_eq!(notices.len(), 3);
        assert!(notices[2].contains("pipewire-alsa"));
        assert!(sound_notices(&avb_media::Snapshot::default()).is_empty());
    }

    #[test]
    fn pictures_that_stop_show_the_camera_off() {
        let now = Instant::now() + Duration::from_secs(10);
        assert_eq!(Pictures::at(None, None, now), Pictures::Awaited);
        let recent = now - Duration::from_millis(100);
        assert_eq!(Pictures::at(Some(recent), None, now), Pictures::Coming);
        let stopped = now - PICTURES_STOPPED;
        assert_eq!(Pictures::at(Some(stopped), None, now), Pictures::Stopped);
        // A bound stream that never brings a picture: its camera is off after a second.
        assert_eq!(Pictures::at(None, Some(recent), now), Pictures::Awaited);
        assert_eq!(Pictures::at(None, Some(stopped), now), Pictures::Stopped);
        assert_eq!(
            Pictures::at(Some(recent), Some(stopped), now),
            Pictures::Coming
        );
    }
}
