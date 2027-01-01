use call_mailbox::{CallId, CallMessage, Link, LinkId, ToCaller, ToOwner};
use tokio::sync::mpsc::{self, UnboundedReceiver};

use super::*;

const MAILBOX: MailboxId = MailboxId([1; 10]);
const KEY: Key = Key([2; 32]);

fn hosts() -> Hosts {
    waking().0
}

fn waking() -> (Hosts, UnboundedReceiver<Wake>) {
    let (wakes, woken) = mpsc::unbounded_channel();
    let storage = Storage::open(None).unwrap();
    let hosts = Hosts::new(storage, Vec::new(), Some("public".into()), wakes);
    (hosts, woken)
}

fn new_line() -> (Line, UnboundedReceiver<Say>) {
    mpsc::unbounded_channel()
}

/// What a connection was told since last asked.
fn told(said: &mut UnboundedReceiver<Say>) -> Vec<String> {
    let mut told = Vec::new();
    while let Ok(say) = said.try_recv() {
        told.push(match say {
            Say::Text(text) => text,
            Say::Close => "close".into(),
        });
    }
    told
}

fn owner_comes(hosts: &Hosts, number: u64) -> UnboundedReceiver<Say> {
    let (line, said) = new_line();
    assert_eq!(
        hosts.enter(Route::Owner(MAILBOX), Some(KEY), number, line),
        Ok((MAILBOX, Role::Owner))
    );
    said
}

fn make_link(hosts: &Hosts, owner: &mut UnboundedReceiver<Say>, lasts: Option<u64>) -> Link {
    let asked = to_text(&FromOwner::MakeLink { lasts });
    assert_eq!(hosts.hear(MAILBOX, Role::Owner, 1, &asked), Heard::Kept);
    match from_text::<ToOwner>(&told(owner)[0]) {
        Some(ToOwner::LinkMade { link }) => link,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_first_owner_claims_the_mailbox_and_only_its_key_opens_it() {
    let hosts = hosts();
    assert!(hosts.owner_may_enter(MAILBOX, &Key([9; 32])));
    let _owner = owner_comes(&hosts, 1);
    assert!(hosts.owner_may_enter(MAILBOX, &KEY));
    assert!(!hosts.owner_may_enter(MAILBOX, &Key([9; 32])));
    let (line, _said) = new_line();
    assert_eq!(
        hosts.enter(Route::Owner(MAILBOX), Some(Key([9; 32])), 2, line),
        Err(Turned::Shut)
    );
    let (line, _said) = new_line();
    assert_eq!(
        hosts.enter(Route::Owner(MAILBOX), None, 3, line),
        Err(Turned::Shut)
    );
}

#[test]
fn a_later_owner_connection_takes_over_and_the_earlier_one_leaving_changes_nothing() {
    let hosts = hosts();
    let mut first = owner_comes(&hosts, 1);
    let mut second = owner_comes(&hosts, 2);
    assert_eq!(told(&mut first), ["close"]);
    hosts.leave(MAILBOX, Role::Owner, 1);
    let listed = to_text(&FromOwner::ListLinks);
    assert_eq!(hosts.hear(MAILBOX, Role::Owner, 1, &listed), Heard::Kept);
    assert!(told(&mut second).is_empty());
    assert_eq!(hosts.hear(MAILBOX, Role::Owner, 2, &listed), Heard::Kept);
    assert_eq!(told(&mut second), [r#"{"type":"links","links":[]}"#]);
}

#[test]
fn callers_are_refused_until_a_link_and_its_owner_are_there() {
    let hosts = hosts();
    let link = LinkId([5; 10]);
    let (line, _said) = new_line();
    assert_eq!(
        hosts.enter(Route::Caller(MAILBOX, link), None, 9, line),
        Err(Turned::Refused(Refusal::Closed))
    );
    let mut owner = owner_comes(&hosts, 1);
    let made = make_link(&hosts, &mut owner, None);
    hosts.leave(MAILBOX, Role::Owner, 1);
    let (line, _said) = new_line();
    assert_eq!(
        hosts.enter(Route::Caller(MAILBOX, made.id), None, 3, line),
        Err(Turned::Refused(Refusal::Away))
    );
    assert_eq!(hosts.links_held(MAILBOX), 1);
}

#[test]
fn a_ring_reaches_the_owner_and_a_hang_up_closes_the_caller() {
    let hosts = hosts();
    let mut owner = owner_comes(&hosts, 1);
    let made = make_link(&hosts, &mut owner, Some(3600));
    let (line, mut caller) = new_line();
    assert_eq!(
        hosts.enter(Route::Caller(MAILBOX, made.id), None, 2, line),
        Ok((MAILBOX, Role::Caller))
    );
    let (busy_line, _busy) = new_line();
    assert_eq!(
        hosts.enter(Route::Caller(MAILBOX, made.id), None, 3, busy_line),
        Err(Turned::Refused(Refusal::Busy))
    );

    let call = CallId(7);
    let ring = to_text(&FromCaller::Ring {
        call,
        name: "Desk".into(),
        proof: "p".into(),
        preview: true,
    });
    assert_eq!(hosts.hear(MAILBOX, Role::Caller, 2, &ring), Heard::Kept);
    // Both sides hear of the call's relays, none here, before the owner hears it rings.
    let owner_told = told(&mut owner);
    assert_eq!(
        from_text::<ToOwner>(&owner_told[0]),
        Some(ToOwner::Relays {
            call,
            relays: Vec::new()
        })
    );
    assert!(matches!(
        from_text::<ToOwner>(&owner_told[1]),
        Some(ToOwner::Rung {
            call: CallId(7),
            preview: true,
            ..
        })
    ));
    assert_eq!(
        from_text::<ToCaller>(&told(&mut caller)[0]),
        Some(ToCaller::Relays {
            call,
            relays: Vec::new()
        })
    );

    let hang_up = to_text(&FromOwner::Call {
        call,
        message: CallMessage::HangUp,
    });
    assert_eq!(hosts.hear(MAILBOX, Role::Owner, 1, &hang_up), Heard::Kept);
    let caller_told = told(&mut caller);
    assert_eq!(
        from_text::<ToCaller>(&caller_told[0]),
        Some(ToCaller::Call {
            call,
            message: CallMessage::HangUp
        })
    );
    assert_eq!(caller_told[1], "close");
    hosts.leave(MAILBOX, Role::Caller, 2);
    assert!(told(&mut owner).is_empty());
}

#[test]
fn a_caller_leaving_mid_call_tells_the_owner() {
    let hosts = hosts();
    let mut owner = owner_comes(&hosts, 1);
    let made = make_link(&hosts, &mut owner, None);
    let (line, _caller) = new_line();
    hosts
        .enter(Route::Caller(MAILBOX, made.id), None, 2, line)
        .unwrap();
    let ring = to_text(&FromCaller::Ring {
        call: CallId(8),
        name: "Desk".into(),
        proof: "p".into(),
        preview: false,
    });
    hosts.hear(MAILBOX, Role::Caller, 2, &ring);
    told(&mut owner);
    hosts.leave(MAILBOX, Role::Caller, 2);
    assert_eq!(
        from_text::<ToOwner>(&told(&mut owner)[0]),
        Some(ToOwner::CallerLeft { call: CallId(8) })
    );
}

#[test]
fn the_sweep_lets_expired_links_go_whether_or_not_the_mailbox_is_in_use() {
    let hosts = hosts();
    let mut owner = owner_comes(&hosts, 1);
    let short = make_link(&hosts, &mut owner, Some(60));
    let long = make_link(&hosts, &mut owner, None);
    let expired = short.expires.unwrap() + 1;
    hosts.sweep(expired);
    assert_eq!(hosts.links_held(MAILBOX), 1);

    make_link(&hosts, &mut owner, Some(60));
    hosts.leave(MAILBOX, Role::Owner, 1);
    assert_eq!(hosts.links_held(MAILBOX), 2);
    hosts.sweep(unix_now() + 61);
    assert_eq!(hosts.links_held(MAILBOX), 1);
    let kept = hosts.storage.load(MAILBOX).unwrap().unwrap();
    assert_eq!(kept.links, [long]);
}

#[test]
fn a_ring_wakes_a_phone_that_left_its_token() {
    let (hosts, mut woken) = waking();
    let mut owner = owner_comes(&hosts, 1);
    let made = make_link(&hosts, &mut owner, None);
    hosts.hear(MAILBOX, Role::Owner, 1, &to_text(&FromOwner::WakeKey));
    assert_eq!(told(&mut owner), [r#"{"type":"wake-key","key":"public"}"#]);
    let token = Some("token".to_owned());
    hosts.hear(
        MAILBOX,
        Role::Owner,
        1,
        &to_text(&FromOwner::WakeBy { token }),
    );
    assert_eq!(woken.try_recv(), Ok((MAILBOX, "token".into())));
    hosts.leave(MAILBOX, Role::Owner, 1);

    let ring = to_text(&FromCaller::Ring {
        call: CallId(7),
        name: "Desk".into(),
        proof: "p".into(),
        preview: false,
    });
    let calls = |number| {
        let (line, caller) = new_line();
        hosts
            .enter(Route::Caller(MAILBOX, made.id), None, number, line)
            .unwrap();
        hosts.hear(MAILBOX, Role::Caller, number, &ring);
        caller
    };
    let _caller = calls(2);
    assert_eq!(woken.try_recv(), Ok((MAILBOX, "token".into())));
    let mut owner = owner_comes(&hosts, 3);
    assert!(matches!(
        from_text::<ToOwner>(&told(&mut owner)[1]),
        Some(ToOwner::Rung { .. })
    ));
    hosts.leave(MAILBOX, Role::Owner, 3);
    hosts.leave(MAILBOX, Role::Caller, 2);

    let mut caller = calls(4);
    hosts.cannot_wake(MAILBOX, "token");
    assert_eq!(
        told(&mut caller)[1..],
        [r#"{"type":"refused","why":"away"}"#, "close"]
    );
}
