//! Two apps' calls through a mailbox service on this computer.

#[path = "support/server.rs"]
mod server;

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use call_mailbox::Secret;
use internet_calling::{
    CallLink, Ended, InternetCalling, MailboxState, Phase, Settings, Snapshot, start,
};
use server::Server;

/// How long a test waits for what it expects.
const WAIT: Duration = Duration::from_secs(10);

const DAY: Duration = Duration::from_secs(24 * 3600);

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

fn app(server: &Server, folder: &Folder, name: &str) -> InternetCalling {
    let settings = Settings {
        service: server.service(),
        name: name.into(),
        store: folder.0.join(format!("{name}.json")),
    };
    start(settings, || {}).unwrap()
}

fn wait_for(calling: &InternetCalling, what: &str, done: impl Fn(&Snapshot) -> bool) -> Snapshot {
    let until = Instant::now() + WAIT;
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
    let server = Server::start("127.0.0.1:0").unwrap();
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
    let server = Server::start("127.0.0.1:0").unwrap();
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
    let server = Server::start("127.0.0.1:0").unwrap();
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
    let server = Server::start("127.0.0.1:0").unwrap();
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
    let server = Server::start("127.0.0.1:0").unwrap();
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
    let server = Server::start("127.0.0.1:0").unwrap();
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
    let server = Server::start("127.0.0.1:0").unwrap();
    let folder = Folder::new("dropped");
    let maker = app(&server, &folder, "Mac mini");
    let caller = app(&server, &folder, "Linux Desktop");
    let first = made_link(&maker);

    server.cut_after_link();
    maker.make_link(None);
    let snapshot = wait_for(&maker, "the second link", |snapshot| {
        snapshot.mailbox == MailboxState::Connected && snapshot.links.len() == 2
    });
    assert!(!server.cut_pending());
    assert_eq!(server.links_held(first.mailbox), 2);
    let second = snapshot.links[1];
    assert_eq!(second.expires, None);

    caller.open(second.link);
    wait_for(&maker, "the ring", in_phase(Phase::Incoming));
}
