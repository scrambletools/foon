//! Two apps' calls through a mailbox service: mailbox-server on 127.0.0.1, or the one `INTERNET_CALLING_SERVICE` names, such as `wrangler dev`'s at http://127.0.0.1:8787, without a `WAKE_KEY`.
//! Their calls ask no STUN server for their address outside the network, unless `INTERNET_CALLING_STUN` names one as `host:port`.

use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use call_mailbox::Secret;
use internet_calling::{
    CallLink, Ended, Frame, InternetCalling, Kind, MOST_RATE, MailboxState, Media, MediaState,
    Phase, Preview, Routing, Settings, Snapshot, start,
};
use mailbox_server::Server;

/// How long a test waits for what it expects.
const WAIT: Duration = Duration::from_secs(10);

const DAY: Duration = Duration::from_secs(24 * 3600);

/// How soon a hang up ends the call: at once on the side that hangs up, and as soon as the message arrives on the other.
const HANGING_UP: Duration = Duration::from_millis(200);
const HEARING_IT: Duration = Duration::from_secs(1);

/// The mailbox service a test rings through.
enum Mailboxes {
    Here(Server),
    Elsewhere(String),
}

impl Mailboxes {
    fn start() -> Mailboxes {
        match std::env::var("INTERNET_CALLING_SERVICE") {
            Ok(service) if !service.is_empty() => Mailboxes::Elsewhere(service),
            _ => Mailboxes::Here(Server::start(mailbox_server::Settings::default()).unwrap()),
        }
    }

    fn service(&self) -> String {
        match self {
            Mailboxes::Here(server) => server.service(),
            Mailboxes::Elsewhere(service) => service.clone(),
        }
    }

    /// The test's own server, for the tests that reach into it.
    fn here(&self) -> Option<&Server> {
        match self {
            Mailboxes::Here(server) => Some(server),
            Mailboxes::Elsewhere(_) => None,
        }
    }
}

/// A folder for a test's stores, gone after the test.
struct Folder(PathBuf);

impl Folder {
    fn new(test: &str) -> Folder {
        let path =
            std::env::temp_dir().join(format!("internet-calling-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Folder(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn app(server: &Mailboxes, folder: &Folder, name: &str) -> InternetCalling {
    let settings = Settings {
        service: server.service(),
        name: name.into(),
        store: folder.0.join(format!("{name}.json")),
        stun: std::env::var("INTERNET_CALLING_STUN")
            .into_iter()
            .filter(|server| !server.is_empty())
            .collect(),
        routing: Routing::Every,
        most: MOST_RATE,
    };
    start(settings, || {}).unwrap()
}

fn wait_for(calling: &InternetCalling, what: &str, done: impl Fn(&Snapshot) -> bool) -> Snapshot {
    wait_within(calling, what, WAIT, done)
}

fn wait_within(
    calling: &InternetCalling,
    what: &str,
    within: Duration,
    done: impl Fn(&Snapshot) -> bool,
) -> Snapshot {
    let until = Instant::now() + within;
    loop {
        let snapshot = calling.snapshot();
        if done(&snapshot) {
            return snapshot;
        }
        assert!(Instant::now() < until, "waited for {what}: {snapshot:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn phase(snapshot: &Snapshot) -> Option<Phase> {
    snapshot.call.as_ref().map(|call| call.phase)
}

fn in_phase(phase_wanted: Phase) -> impl Fn(&Snapshot) -> bool {
    move |snapshot| phase(snapshot) == Some(phase_wanted)
}

fn made_link(maker: &InternetCalling) -> CallLink {
    maker.make_link(Some(DAY));
    let snapshot = wait_for(maker, "a link", |snapshot| {
        snapshot.mailbox == MailboxState::Connected && snapshot.links.len() == 1
    });
    snapshot.links[0].link
}

#[test]
fn a_link_rings_its_maker_who_answers_and_the_call_ends() {
    let server = Mailboxes::start();
    let folder = Folder::new("answered");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let link = made_link(&maker);
    assert!(link.to_string().starts_with("https://call.foon.run/"));
    assert!(maker.snapshot().links[0].expires.is_some());

    caller.open(link, false);
    let rung = wait_for(&maker, "the ring", in_phase(Phase::Incoming));
    assert_eq!(rung.call.unwrap().name, "Linux Desktop");
    let ringing = wait_for(&caller, "ringing", in_phase(Phase::Ringing));
    assert_eq!(ringing.call.unwrap().name, "Mac mini");

    maker.answer(true);
    wait_for(&maker, "the call", in_phase(Phase::InCall));
    wait_for(&caller, "the call", in_phase(Phase::InCall));
    std::thread::sleep(Duration::from_secs(6));
    for side in [&maker, &caller] {
        let call = side.snapshot().call.unwrap();
        assert_eq!(call.phase, Phase::InCall);
        assert!(!call.quiet, "{call:?}");
    }

    caller.leave();
    wait_for(&caller, "leaving", in_phase(Phase::Ended(Ended::Left)));
    wait_for(&maker, "the hang up", in_phase(Phase::Ended(Ended::HungUp)));
}

#[test]
fn a_declined_link_rings_again() {
    let server = Mailboxes::start();
    let folder = Folder::new("declined");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let link = made_link(&maker);

    caller.open(link, false);
    wait_for(&maker, "the ring", in_phase(Phase::Incoming));
    maker.answer(false);
    wait_for(&caller, "declined", in_phase(Phase::Ended(Ended::Declined)));
    wait_for(&maker, "declining", in_phase(Phase::Ended(Ended::Left)));
    maker.dismiss();
    caller.dismiss();
    wait_for(&caller, "no call", |snapshot| snapshot.call.is_none());

    caller.open(link, false);
    wait_for(&maker, "the second ring", in_phase(Phase::Incoming));
    caller.leave();
    wait_for(
        &maker,
        "a missed call",
        in_phase(Phase::Ended(Ended::Missed)),
    );
}

/// The maker's links, once its mailbox is connected and holds `count` of them.
fn made_links(maker: &InternetCalling, count: usize) -> Vec<CallLink> {
    let snapshot = wait_for(maker, "links", |snapshot| {
        snapshot.mailbox == MailboxState::Connected && snapshot.links.len() == count
    });
    snapshot.links.iter().map(|made| made.link).collect()
}

#[test]
fn a_withdrawn_link_is_unavailable() {
    let server = Mailboxes::start();
    let folder = Folder::new("withdrawn");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let link = made_link(&maker);
    maker.withdraw(link.link);
    wait_for(&maker, "no links", |snapshot| snapshot.links.is_empty());
    std::thread::sleep(Duration::from_millis(200));

    caller.open(link, false);
    wait_for(
        &caller,
        "unavailable",
        in_phase(Phase::Ended(Ended::Unavailable)),
    );
    assert_eq!(maker.snapshot().call, None);
}

#[test]
fn a_link_without_its_secret_rings_nobody() {
    let server = Mailboxes::start();
    let folder = Folder::new("forged");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let link = made_link(&maker);
    let forged = CallLink {
        secret: Secret([0; 16]),
        ..link
    };

    caller.open(forged, false);
    wait_for(
        &caller,
        "unreachable",
        in_phase(Phase::Ended(Ended::Unreachable)),
    );
    assert_eq!(maker.snapshot().call, None);
}

#[test]
fn a_maker_in_a_call_is_busy() {
    let server = Mailboxes::start();
    let folder = Folder::new("busy");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let third = app(&server, &folder, "Pi");
    let link = made_link(&maker);

    caller.open(link, false);
    wait_for(&maker, "the ring", in_phase(Phase::Incoming));
    maker.answer(true);
    wait_for(&caller, "the call", in_phase(Phase::InCall));

    third.open(link, false);
    wait_for(&third, "busy", in_phase(Phase::Ended(Ended::Busy)));
    assert_eq!(phase(&maker.snapshot()), Some(Phase::InCall));
}

#[test]
fn a_maker_away_is_unreachable_and_its_links_outlast_a_restart() {
    let server = Mailboxes::start();
    let folder = Folder::new("restart");
    let caller = app(&server, &folder, "Linux Desktop");
    let maker = app(&server, &folder, "Mac mini");
    let link = made_link(&maker);
    drop(maker);
    std::thread::sleep(Duration::from_millis(200));

    caller.open(link, false);
    wait_for(
        &caller,
        "unreachable",
        in_phase(Phase::Ended(Ended::Unreachable)),
    );
    caller.dismiss();

    let maker = app(&server, &folder, "Mac mini");
    let snapshot = wait_for(&maker, "its link again", |snapshot| {
        snapshot.mailbox == MailboxState::Connected && snapshot.links.len() == 1
    });
    assert_eq!(snapshot.links[0].link, link);
    caller.open(link, false);
    wait_for(&maker, "the ring", in_phase(Phase::Incoming));
}

#[test]
fn a_link_asked_for_as_the_line_drops_is_asked_for_again() {
    let server = Mailboxes::start();
    let folder = Folder::new("dropped");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let first = made_link(&maker);
    let Some(here) = server.here() else {
        eprintln!("this test cuts lines in a mailbox server of its own");
        return;
    };

    here.cut_after_link();
    maker.make_link(None);
    let snapshot = wait_for(&maker, "the second link", |snapshot| {
        snapshot.mailbox == MailboxState::Connected && snapshot.links.len() == 2
    });
    assert!(!here.cut_pending());
    assert_eq!(here.links_held(first.mailbox), 2);
    let second = snapshot.links[1];
    assert_eq!(second.expires, None);

    caller.open(second.link, false);
    wait_for(&maker, "the ring", in_phase(Phase::Incoming));
}

/// Answers a call from `caller` to `maker`'s link.
fn in_call(maker: &InternetCalling, caller: &InternetCalling, link: CallLink) {
    caller.open(link, false);
    wait_for(maker, "the ring", in_phase(Phase::Incoming));
    maker.answer(true);
    wait_for(maker, "the call", in_phase(Phase::InCall));
    wait_for(caller, "the call", in_phase(Phase::InCall));
}

#[test]
fn hanging_up_ends_both_sides_at_once() {
    let server = Mailboxes::start();
    let folder = Folder::new("snappy");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let link = made_link(&maker);

    in_call(&maker, &caller, link);
    caller.leave();
    let left = Phase::Ended(Ended::Left);
    wait_within(&caller, "the caller hanging up", HANGING_UP, in_phase(left));
    let hung_up = Phase::Ended(Ended::HungUp);
    wait_within(
        &maker,
        "the maker hearing it",
        HEARING_IT,
        in_phase(hung_up),
    );
    maker.dismiss();
    caller.dismiss();
    wait_for(&caller, "no call", |snapshot| snapshot.call.is_none());

    in_call(&maker, &caller, link);
    maker.leave();
    wait_within(&maker, "the maker hanging up", HANGING_UP, in_phase(left));
    wait_within(
        &caller,
        "the caller hearing it",
        HEARING_IT,
        in_phase(hung_up),
    );
}

/// What a side's media receiver brought.
#[derive(Debug, Default)]
struct Heard {
    sounds: usize,
    pictures: usize,
    rates: usize,
    rate: u64,
    keyframes_wanted: usize,
}

impl Heard {
    /// Takes what has come, checking each frame against what was sent for its time.
    fn take(&mut self, media: &Receiver<Media>) {
        while let Ok(media) = media.try_recv() {
            match media {
                Media::Frame { frame, .. } => match frame.kind {
                    Kind::Sound => {
                        assert_eq!(frame, sound(frame.time));
                        self.sounds += 1;
                    }
                    Kind::Picture => {
                        assert_eq!(frame, picture(frame.time));
                        self.pictures += 1;
                    }
                },
                Media::Rate(rate) => {
                    assert!(rate > 0);
                    self.rates += 1;
                    self.rate = rate;
                }
                Media::KeyframeWanted => self.keyframes_wanted += 1,
            }
        }
    }
}

/// A 20 ms sound frame for `time`.
fn sound(time: Duration) -> Frame {
    Frame {
        kind: Kind::Sound,
        time,
        data: format!("sound at {} ms", time.as_millis())
            .into_bytes()
            .into(),
    }
}

/// A picture frame for `time`: a parameter set and a slice too big for one datagram, in Annex B form.
fn picture(time: Duration) -> Frame {
    let mut data = vec![0, 0, 0, 1, 0x67, 0x42, 0xe0, 0x1f, 0x8c, 0x8d];
    data.extend([0, 0, 0, 1, 0x68, 0xce, 0x3c, 0x80]);
    data.extend([0, 0, 0, 1, 0x65]);
    let seed = time.as_millis() as usize;
    data.extend((0..3_000).map(|at| ((seed + at) % 250 + 1) as u8));
    Frame {
        kind: Kind::Picture,
        time,
        data: data.into(),
    }
}

/// Sends sound every 20 ms and picture every 40 ms from `from` until `to` has heard enough of both.
fn carries(from: &InternetCalling, to: &Receiver<Media>, heard: &mut Heard) {
    let sending = from.sending();
    let until = Instant::now() + WAIT;
    for step in 0u64.. {
        let time = Duration::from_millis(20 * step);
        assert!(sending.send(sound(time)));
        if step % 2 == 0 {
            assert!(sending.send(picture(time)));
        }
        std::thread::sleep(Duration::from_millis(20));
        heard.take(to);
        if heard.sounds >= 20 && heard.pictures >= 10 {
            return;
        }
        assert!(Instant::now() < until, "waited for frames: {heard:?}");
    }
}

fn media_state(snapshot: &Snapshot) -> Option<MediaState> {
    snapshot.call.as_ref().map(|call| call.media)
}

#[test]
fn a_call_carries_sound_and_picture_both_ways() {
    let server = Mailboxes::start();
    let folder = Folder::new("media");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let (maker_media, caller_media) = (maker.media(), caller.media());
    let link = made_link(&maker);
    assert!(!caller.sending().send(sound(Duration::ZERO)));

    in_call(&maker, &caller, link);
    for side in [&maker, &caller] {
        wait_for(side, "sound and picture", |snapshot| {
            media_state(snapshot) == Some(MediaState::Connected)
        });
    }
    let (mut at_maker, mut at_caller) = (Heard::default(), Heard::default());
    carries(&caller, &maker_media, &mut at_maker);
    carries(&maker, &caller_media, &mut at_caller);
    assert!(caller.sending().want_keyframe());
    let until = Instant::now() + WAIT;
    while at_maker.keyframes_wanted == 0 || at_maker.rates == 0 || at_caller.rates == 0 {
        assert!(
            Instant::now() < until,
            "waited for a keyframe request and rates: {at_maker:?} {at_caller:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
        at_maker.take(&maker_media);
        at_caller.take(&caller_media);
    }

    caller.leave();
    wait_for(&maker, "the hang up", in_phase(Phase::Ended(Ended::HungUp)));
    assert!(!caller.sending().send(sound(Duration::ZERO)));
    assert!(!maker.sending().send(sound(Duration::ZERO)));
}

#[test]
fn both_sides_keep_to_what_the_one_that_saves_asks_for() {
    let server = Mailboxes::start();
    let folder = Folder::new("saving");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let (maker_media, caller_media) = (maker.media(), caller.media());
    let link = made_link(&maker);
    caller.sending().set_most(500_000);

    in_call(&maker, &caller, link);
    let (mut at_maker, mut at_caller) = (Heard::default(), Heard::default());
    let until = Instant::now() + WAIT;
    while at_maker.rate != 500_000 || at_caller.rate != 500_000 {
        assert!(Instant::now() < until, "{at_maker:?} {at_caller:?}");
        std::thread::sleep(Duration::from_millis(20));
        at_maker.take(&maker_media);
        at_caller.take(&caller_media);
    }

    maker.sending().set_most(300_000);
    let until = Instant::now() + WAIT;
    while at_maker.rate != 300_000 {
        assert!(Instant::now() < until, "{at_maker:?}");
        std::thread::sleep(Duration::from_millis(20));
        at_maker.take(&maker_media);
    }
    assert_eq!(at_caller.rate, 500_000);
}

fn preview_is(preview: Preview) -> impl Fn(&Snapshot) -> bool {
    move |snapshot| {
        snapshot
            .call
            .as_ref()
            .is_some_and(|call| call.preview == preview)
    }
}

#[test]
fn a_preview_carries_the_caller_before_the_maker_answers() {
    let server = Mailboxes::start();
    let folder = Folder::new("preview");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let (maker_media, caller_media) = (maker.media(), caller.media());
    let link = made_link(&maker);
    maker.previews(link.link, true);
    wait_for(&maker, "the link to ask for previews", |snapshot| {
        snapshot
            .links
            .iter()
            .any(|made| made.link.link == link.link && made.previews)
    });

    caller.open(link, true);
    for side in [&maker, &caller] {
        wait_for(side, "the preview's sound and picture", |snapshot| {
            preview_is(Preview::Running)(snapshot)
                && media_state(snapshot) == Some(MediaState::Connected)
        });
    }
    assert_eq!(phase(&maker.snapshot()), Some(Phase::Incoming));
    assert_eq!(phase(&caller.snapshot()), Some(Phase::Ringing));
    // The maker sends nothing until it answers.
    assert!(!maker.sending().send(sound(Duration::ZERO)));
    let mut at_maker = Heard::default();
    carries(&caller, &maker_media, &mut at_maker);

    // Stopped, the caller's sound and pictures stop with it, and the call rings on.
    caller.permit_preview(false);
    wait_for(&caller, "the preview to stop", preview_is(Preview::Off));
    wait_for(&maker, "the preview to stop", preview_is(Preview::Off));
    assert!(!caller.sending().send(sound(Duration::ZERO)));
    assert_eq!(phase(&maker.snapshot()), Some(Phase::Incoming));

    // Answered, the media the preview connected carries both ways.
    maker.answer(true);
    wait_for(&caller, "the answer", in_phase(Phase::InCall));
    let (mut at_maker, mut at_caller) = (Heard::default(), Heard::default());
    carries(&caller, &maker_media, &mut at_maker);
    carries(&maker, &caller_media, &mut at_caller);
    caller.leave();
    wait_for(&maker, "the hang up", in_phase(Phase::Ended(Ended::HungUp)));
}

#[test]
fn a_ring_without_a_preview_is_not_asked_for_one() {
    let server = Mailboxes::start();
    let folder = Folder::new("no-preview");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let link = made_link(&maker);
    maker.previews(link.link, true);
    caller.open(link, false);
    wait_for(&caller, "the ring", in_phase(Phase::Ringing));
    wait_for(&maker, "the ring", in_phase(Phase::Incoming));
    std::thread::sleep(Duration::from_millis(300));
    for side in [&maker, &caller] {
        assert!(preview_is(Preview::Off)(&side.snapshot()));
    }
    assert!(!caller.sending().send(sound(Duration::ZERO)));
    caller.leave();
    wait_for(&maker, "the cancel", |snapshot| {
        matches!(phase(snapshot), Some(Phase::Ended(_)))
    });
}

#[test]
fn quitting_during_a_call_ends_it_on_the_other_side_at_once() {
    let server = Mailboxes::start();
    let folder = Folder::new("quitting");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let link = made_link(&maker);

    in_call(&maker, &caller, link);
    drop(caller);
    let hung_up = Phase::Ended(Ended::HungUp);
    wait_within(&maker, "the caller quitting", HEARING_IT, in_phase(hung_up));
    maker.dismiss();

    let caller = app(&server, &folder, "Linux Desktop");
    in_call(&maker, &caller, link);
    drop(maker);
    wait_within(&caller, "the maker quitting", HEARING_IT, in_phase(hung_up));
}

/// A short link expires while its maker's mailbox sits idle past two of its pings, and the mailbox still rings; slow, so run by name, as against a deployed service.
#[test]
#[ignore = "takes over a minute"]
fn a_link_expires_and_an_idle_mailbox_still_rings() {
    let server = Mailboxes::start();
    let folder = Folder::new("idle");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    maker.make_link(Some(Duration::from_secs(15)));
    let short = made_links(&maker, 1)[0];
    maker.make_link(Some(DAY));
    let long = made_links(&maker, 2)
        .into_iter()
        .find(|link| *link != short)
        .unwrap();

    std::thread::sleep(Duration::from_secs(75));
    let snapshot = maker.snapshot();
    assert_eq!(snapshot.mailbox, MailboxState::Connected);
    assert_eq!(snapshot.links.len(), 1, "{snapshot:?}");

    caller.open(short, false);
    wait_for(
        &caller,
        "unavailable",
        in_phase(Phase::Ended(Ended::Unavailable)),
    );
    caller.dismiss();
    caller.open(long, false);
    wait_for(&maker, "a ring", in_phase(Phase::Incoming));
    caller.leave();
    wait_for(&maker, "the ring over", |snapshot| {
        matches!(phase(snapshot), Some(Phase::Ended(_)) | None)
    });
}

#[test]
fn a_phone_asleep_hears_the_ring_it_was_woken_for() {
    let server = Mailboxes::start();
    let folder = Folder::new("asleep");
    let caller = app(&server, &folder, "Linux Desktop");
    let maker = app(&server, &folder, "Phone");
    let link = made_link(&maker);
    maker.wake_by(Some("a-token".into()));
    std::thread::sleep(Duration::from_millis(200));
    drop(maker);
    std::thread::sleep(Duration::from_millis(200));

    caller.open(link, false);
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(phase(&caller.snapshot()), Some(Phase::Calling));
    let maker = app(&server, &folder, "Phone");
    maker.woken();
    let rung = wait_for(&maker, "the ring", in_phase(Phase::Incoming));
    assert_eq!(rung.call.unwrap().name, "Linux Desktop");
    wait_for(&caller, "ringing", in_phase(Phase::Ringing));
    maker.answer(true);
    wait_for(&caller, "the call", in_phase(Phase::InCall));
    wait_for(&maker, "the call", in_phase(Phase::InCall));
}

#[test]
fn a_service_without_a_key_wakes_nobody_and_says_so() {
    let server = Mailboxes::start();
    let folder = Folder::new("keyless");
    let maker = app(&server, &folder, "Phone");
    made_link(&maker);
    maker.ask_wake_key();
    std::thread::sleep(Duration::from_millis(300));
    if server.here().is_some() {
        assert_eq!(maker.snapshot().wake_key, None);
    }
}

/// Shows that the service's key for Apple is good and that Apple is reached: only then does Apple say that it doesn't know the phone.
#[test]
#[ignore = "needs INTERNET_CALLING_SERVICE to name a service with Apple's key, and asks Apple"]
fn apple_tells_the_service_that_a_phone_is_unknown() {
    let server = Mailboxes::start();
    let folder = Folder::new("apple");
    let maker = app(&server, &folder, "maker");
    let link = made_link(&maker);
    maker.ask_wake_key();
    wait_for(&maker, "the service to have a key for Apple", |snapshot| {
        snapshot.wakes_apple
    });
    maker.wake_by(Some(format!("apple:{:064x}", std::process::id())));
    std::thread::sleep(Duration::from_secs(1));
    let caller = app(&server, &folder, "caller");
    caller.open(link, false);
    wait_within(
        &maker,
        "Apple's answer",
        Duration::from_secs(30),
        |snapshot| snapshot.wakes_gone > 0,
    );
    caller.leave();
}
