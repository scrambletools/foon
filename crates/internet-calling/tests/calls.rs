//! Two apps' calls through a mailbox service: mailbox-server on 127.0.0.1, or the one `INTERNET_CALLING_SERVICE` names, such as `wrangler dev`'s at http://127.0.0.1:8787.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use call_mailbox::Secret;
use internet_calling::{
    CallLink, Ended, InternetCalling, MailboxState, Phase, Settings, Snapshot, start,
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
    assert!(link.to_string().starts_with("https://foon.run/call/"));
    assert!(maker.snapshot().links[0].expires.is_some());

    caller.open(link);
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

    caller.open(link);
    wait_for(&maker, "the ring", in_phase(Phase::Incoming));
    maker.answer(false);
    wait_for(&caller, "declined", in_phase(Phase::Ended(Ended::Declined)));
    wait_for(&maker, "declining", in_phase(Phase::Ended(Ended::Left)));
    maker.dismiss();
    caller.dismiss();
    wait_for(&caller, "no call", |snapshot| snapshot.call.is_none());

    caller.open(link);
    wait_for(&maker, "the second ring", in_phase(Phase::Incoming));
    caller.leave();
    wait_for(
        &maker,
        "a missed call",
        in_phase(Phase::Ended(Ended::Missed)),
    );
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

    caller.open(link);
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

    caller.open(forged);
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

    caller.open(link);
    wait_for(&maker, "the ring", in_phase(Phase::Incoming));
    maker.answer(true);
    wait_for(&caller, "the call", in_phase(Phase::InCall));

    third.open(link);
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

    caller.open(link);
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
    caller.open(link);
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

    caller.open(second.link);
    wait_for(&maker, "the ring", in_phase(Phase::Incoming));
}

/// Answers a call from `caller` to `maker`'s link.
fn in_call(maker: &InternetCalling, caller: &InternetCalling, link: CallLink) {
    caller.open(link);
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
