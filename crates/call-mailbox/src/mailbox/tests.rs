use super::*;
use crate::message::{CallMessage, from_text, to_text};

const NOW: u64 = 1_800_000_000;
const HOUR: u64 = 3_600;
const DAY: u64 = 24 * HOUR;
const KEY: Key = Key([1; 32]);
const LINK: LinkId = LinkId([2; 10]);
const CALL: CallId = CallId(0x1234);

/// A mailbox with its owner connected and one link, lasting a day.
fn ready() -> Mailbox {
    let mut mailbox = Mailbox::new(&KEY);
    mailbox.owner_came();
    mailbox.from_owner(FromOwner::MakeLink { lasts: Some(DAY) }, NOW, || LINK);
    mailbox
}

fn ring() -> FromCaller {
    FromCaller::Ring {
        call: CALL,
        name: "Linux Desktop".into(),
        proof: "proof".into(),
        preview: true,
    }
}

fn ringing() -> CallMessage {
    CallMessage::Ringing {
        name: "Mac mini".into(),
        proof: "proof".into(),
    }
}

fn from_caller(message: CallMessage) -> FromCaller {
    FromCaller::Call {
        call: CALL,
        message,
    }
}

fn from_owner(message: CallMessage) -> FromOwner {
    FromOwner::Call {
        call: CALL,
        message,
    }
}

/// A mailbox whose link was opened and rung.
fn rung() -> Mailbox {
    let mut mailbox = ready();
    mailbox.knock(LINK, NOW).unwrap();
    mailbox.from_caller(ring());
    mailbox
}

#[test]
fn a_new_link_is_stored_with_an_alarm_for_its_end() {
    let mut mailbox = Mailbox::new(&KEY);
    mailbox.owner_came();
    let made = mailbox.from_owner(FromOwner::MakeLink { lasts: Some(DAY) }, NOW, || LINK);
    let link = Link {
        id: LINK,
        expires: Some(NOW + DAY),
    };
    assert_eq!(
        made,
        vec![
            Effect::Store,
            Effect::Alarm(Some(NOW + DAY)),
            Effect::ToOwner(ToOwner::LinkMade { link }),
        ]
    );
    assert_eq!(mailbox.stored().links, vec![link]);
}

#[test]
fn a_ring_reaches_the_owner_and_the_call_passes_both_ways() {
    let mut mailbox = ready();
    assert_eq!(
        mailbox.knock(LINK, NOW),
        Ok(vec![Effect::CallerIs(Caller::Knocked(LINK))])
    );
    assert_eq!(
        mailbox.from_caller(ring()),
        vec![
            Effect::CallerIs(Caller::InCall(CALL)),
            Effect::Relays(CALL),
            Effect::ToOwner(ToOwner::Rung {
                call: CALL,
                link: LINK,
                name: "Linux Desktop".into(),
                proof: "proof".into(),
                preview: true,
            }),
        ]
    );
    assert_eq!(
        mailbox.from_owner(from_owner(ringing()), NOW, || LINK),
        vec![Effect::ToCaller(ToCaller::Call {
            call: CALL,
            message: ringing()
        })]
    );
    assert_eq!(
        mailbox.from_caller(from_caller(CallMessage::Alive)),
        vec![Effect::ToOwner(ToOwner::Call {
            call: CALL,
            message: CallMessage::Alive
        })]
    );
    assert_eq!(
        mailbox.from_owner(from_owner(CallMessage::HangUp), NOW, || LINK),
        vec![
            Effect::ToCaller(ToCaller::Call {
                call: CALL,
                message: CallMessage::HangUp
            }),
            Effect::CloseCaller,
            Effect::EndRelays(CALL),
        ]
    );
    assert_eq!(mailbox.caller(), None);
    assert!(mailbox.knock(LINK, NOW + HOUR).is_ok());
}

#[test]
fn the_caller_ending_the_call_frees_the_mailbox() {
    let mut mailbox = rung();
    assert_eq!(
        mailbox.from_caller(from_caller(CallMessage::Cancel)),
        vec![
            Effect::ToOwner(ToOwner::Call {
                call: CALL,
                message: CallMessage::Cancel
            }),
            Effect::CloseCaller,
            Effect::EndRelays(CALL),
        ]
    );
    assert_eq!(mailbox.caller(), None);
}

#[test]
fn one_caller_at_a_time() {
    let mut mailbox = ready();
    assert!(mailbox.knock(LINK, NOW).is_ok());
    assert_eq!(mailbox.knock(LINK, NOW), Err(Refusal::Busy));
    mailbox.from_caller(ring());
    assert_eq!(mailbox.knock(LINK, NOW), Err(Refusal::Busy));
}

#[test]
fn closed_links_say_so_before_busy_or_away() {
    let mut mailbox = rung();
    mailbox.owner_left();
    assert_eq!(mailbox.knock(LinkId([9; 10]), NOW), Err(Refusal::Closed));
    assert_eq!(mailbox.knock(LINK, NOW + DAY), Err(Refusal::Closed));
}

#[test]
fn withdrawn_links_are_closed() {
    let mut mailbox = ready();
    assert_eq!(
        mailbox.from_owner(FromOwner::Withdraw { link: LINK }, NOW, || LINK),
        vec![
            Effect::Store,
            Effect::Alarm(None),
            Effect::ToOwner(ToOwner::Withdrawn { link: LINK }),
        ]
    );
    assert_eq!(mailbox.knock(LINK, NOW), Err(Refusal::Closed));
    assert_eq!(
        mailbox.from_owner(FromOwner::Withdraw { link: LINK }, NOW, || LINK),
        vec![Effect::ToOwner(ToOwner::Withdrawn { link: LINK })]
    );
}

#[test]
fn away_while_the_owner_is_not_connected() {
    let mut mailbox = ready();
    mailbox.owner_left();
    assert_eq!(mailbox.knock(LINK, NOW), Err(Refusal::Away));
}

#[test]
fn a_ring_after_the_owner_left_is_refused() {
    let mut mailbox = ready();
    mailbox.knock(LINK, NOW).unwrap();
    mailbox.owner_left();
    assert_eq!(
        mailbox.from_caller(ring()),
        vec![
            Effect::ToCaller(ToCaller::Refused { why: Refusal::Away }),
            Effect::CloseCaller,
        ]
    );
    assert_eq!(mailbox.caller(), None);
}

#[test]
fn messages_out_of_turn_are_dropped() {
    let mut mailbox = ready();
    mailbox.knock(LINK, NOW).unwrap();
    assert_eq!(
        mailbox.from_caller(from_caller(CallMessage::Accept)),
        vec![]
    );
    assert_eq!(
        mailbox.from_owner(from_owner(CallMessage::Accept), NOW, || LINK),
        vec![]
    );
    mailbox.from_caller(ring());
    assert_eq!(mailbox.from_caller(ring()), vec![]);
    let other = FromCaller::Call {
        call: CallId(7),
        message: CallMessage::HangUp,
    };
    assert_eq!(mailbox.from_caller(other), vec![]);
    assert_eq!(mailbox.caller(), Some(&Caller::InCall(CALL)));
}

#[test]
fn a_long_name_or_proof_closes_the_caller() {
    let mut mailbox = ready();
    mailbox.knock(LINK, NOW).unwrap();
    let long = FromCaller::Ring {
        call: CALL,
        name: "x".repeat(NAME_MOST + 1),
        proof: String::new(),
        preview: false,
    };
    assert_eq!(mailbox.from_caller(long), vec![Effect::CloseCaller]);
    assert_eq!(mailbox.caller(), None);
}

#[test]
fn either_side_leaving_mid_call_is_told_to_the_other() {
    let mut mailbox = rung();
    assert_eq!(
        mailbox.owner_left(),
        vec![Effect::ToCaller(ToCaller::OwnerLeft { call: CALL })]
    );
    mailbox.owner_came();
    assert_eq!(
        mailbox.caller_left(),
        vec![
            Effect::ToOwner(ToOwner::CallerLeft { call: CALL }),
            Effect::EndRelays(CALL),
        ]
    );
    assert_eq!(mailbox.caller(), None);
}

#[test]
fn a_caller_leaving_before_ringing_tells_nobody() {
    let mut mailbox = ready();
    mailbox.knock(LINK, NOW).unwrap();
    assert_eq!(mailbox.caller_left(), vec![]);
    assert_eq!(mailbox.caller(), None);
}

#[test]
fn the_alarm_takes_expired_links_and_waits_for_the_next() {
    let mut mailbox = ready();
    let hour = LinkId([3; 10]);
    let never = LinkId([4; 10]);
    mailbox.from_owner(FromOwner::MakeLink { lasts: Some(HOUR) }, NOW, || hour);
    mailbox.from_owner(FromOwner::MakeLink { lasts: None }, NOW, || never);
    assert_eq!(
        mailbox.alarm(NOW + HOUR),
        vec![Effect::Store, Effect::Alarm(Some(NOW + DAY))]
    );
    assert_eq!(
        mailbox.alarm(NOW + HOUR),
        vec![Effect::Alarm(Some(NOW + DAY))]
    );
    assert_eq!(
        mailbox.alarm(NOW + DAY),
        vec![Effect::Store, Effect::Alarm(None)]
    );
    assert_eq!(
        mailbox.stored().links,
        vec![Link {
            id: never,
            expires: None
        }]
    );
}

#[test]
fn listing_links_leaves_out_expired_ones() {
    let mut mailbox = ready();
    assert_eq!(
        mailbox.from_owner(FromOwner::ListLinks, NOW + DAY, || LINK),
        vec![
            Effect::Store,
            Effect::Alarm(None),
            Effect::ToOwner(ToOwner::Links { links: vec![] }),
        ]
    );
}

#[test]
fn a_mailbox_holds_only_so_many_links() {
    let mut mailbox = Mailbox::new(&KEY);
    let mut next = 0u8;
    let mut new_link = || {
        next = next.wrapping_add(1);
        LinkId([next; 10])
    };
    for _ in 0..LINKS_MOST {
        mailbox.from_owner(FromOwner::MakeLink { lasts: None }, NOW, &mut new_link);
    }
    assert_eq!(mailbox.stored().links.len(), LINKS_MOST);
    assert_eq!(
        mailbox.from_owner(FromOwner::MakeLink { lasts: None }, NOW, &mut new_link),
        vec![Effect::ToOwner(ToOwner::TooManyLinks)]
    );
}

#[test]
fn a_link_id_already_taken_is_never_given_twice() {
    let mut mailbox = ready();
    assert_eq!(
        mailbox.from_owner(FromOwner::MakeLink { lasts: None }, NOW, || LINK),
        vec![Effect::ToOwner(ToOwner::TooManyLinks)]
    );
    assert_eq!(mailbox.stored().links.len(), 1);
}

#[test]
fn only_its_key_opens_a_mailbox() {
    let mailbox = Mailbox::new(&KEY);
    assert!(mailbox.opens_for(&KEY));
    assert!(!mailbox.opens_for(&Key([2; 32])));
}

#[test]
fn a_restored_mailbox_carries_on_the_call() {
    let stored: Stored = from_text(&to_text(rung().stored())).unwrap();
    let mut mailbox = Mailbox::restore(stored, true, Some(Caller::InCall(CALL)));
    assert_eq!(
        mailbox.from_owner(from_owner(CallMessage::Accept), NOW, || LINK),
        vec![Effect::ToCaller(ToCaller::Call {
            call: CALL,
            message: CallMessage::Accept
        })]
    );
    assert_eq!(mailbox.knock(LINK, NOW), Err(Refusal::Busy));
}

const TOKEN: &str = "dEf-1:APA91b_x";

fn wake_by(token: Option<&str>) -> FromOwner {
    FromOwner::WakeBy {
        token: token.map(str::to_owned),
    }
}

/// A mailbox whose owner's phone sleeps, and can be woken.
fn asleep() -> Mailbox {
    let mut mailbox = ready();
    assert_eq!(
        mailbox.from_owner(wake_by(Some(TOKEN)), NOW, || LINK),
        vec![Effect::Store, Effect::Wake(TOKEN.into(), None)]
    );
    mailbox.owner_left();
    mailbox
}

fn kept_ring() -> Ring {
    Ring {
        call: CALL,
        link: LINK,
        name: "Linux Desktop".into(),
        proof: "proof".into(),
        preview: true,
    }
}

#[test]
fn a_ring_wakes_a_sleeping_phone_which_then_hears_it() {
    let mut mailbox = asleep();
    mailbox.knock(LINK, NOW).unwrap();
    assert_eq!(
        mailbox.from_caller(ring()),
        vec![
            Effect::CallerIs(Caller::Waking(kept_ring())),
            Effect::ToCaller(ToCaller::Waking { call: CALL }),
            Effect::Wake(TOKEN.into(), Some(CALL)),
        ]
    );
    let caller = from_text::<Caller>(&to_text(mailbox.caller().unwrap()));
    let mut mailbox = Mailbox::restore(mailbox.stored().clone(), false, caller);
    let heard = vec![
        Effect::Relays(CALL),
        Effect::ToOwner(ToOwner::from(kept_ring())),
    ];
    assert_eq!(mailbox.owner_came(), heard);
    assert_eq!(mailbox.owner_left(), vec![]);
    assert_eq!(mailbox.owner_came(), heard);
    assert_eq!(
        mailbox.from_owner(from_owner(ringing()), NOW, || LINK),
        vec![
            Effect::CallerIs(Caller::InCall(CALL)),
            Effect::ToCaller(ToCaller::Call {
                call: CALL,
                message: ringing()
            }),
        ]
    );
    assert_eq!(mailbox.owner_came(), vec![]);
}

#[test]
fn a_phone_that_seems_connected_is_rung_and_woken() {
    let mut mailbox = asleep();
    mailbox.owner_came();
    mailbox.knock(LINK, NOW).unwrap();
    assert_eq!(
        mailbox.from_caller(ring())[2..],
        [
            Effect::Relays(CALL),
            Effect::ToOwner(ToOwner::from(kept_ring())),
            Effect::Wake(TOKEN.into(), Some(CALL)),
        ]
    );
}

#[test]
fn a_caller_who_gives_up_while_the_phone_wakes_is_over() {
    let mut mailbox = asleep();
    mailbox.knock(LINK, NOW).unwrap();
    mailbox.from_caller(ring());
    assert_eq!(
        mailbox.from_caller(from_caller(CallMessage::Cancel))[1..],
        [Effect::CloseCaller, Effect::EndRelays(CALL)]
    );
    assert_eq!(mailbox.owner_came(), vec![]);

    mailbox.owner_left();
    mailbox.knock(LINK, NOW).unwrap();
    mailbox.from_caller(ring());
    mailbox.caller_left();
    assert_eq!(mailbox.owner_came(), vec![]);
}

#[test]
fn a_token_that_is_no_more_goes_with_the_ring_that_waits_for_it() {
    let mut mailbox = asleep();
    mailbox.knock(LINK, NOW).unwrap();
    mailbox.from_caller(ring());
    assert_eq!(mailbox.cannot_wake("another"), vec![]);
    assert_eq!(
        mailbox.cannot_wake(TOKEN),
        vec![
            Effect::Store,
            Effect::ToCaller(ToCaller::Refused { why: Refusal::Away }),
            Effect::CloseCaller,
        ]
    );
    assert_eq!(mailbox.knock(LINK, NOW), Err(Refusal::Away));
}

#[test]
fn a_phone_hears_that_its_token_is_no_more() {
    let gone = vec![Effect::ToOwner(ToOwner::WakeGone)];
    let mut mailbox = asleep();
    mailbox.cannot_wake(TOKEN);
    let mut mailbox = Mailbox::restore(mailbox.stored().clone(), true, None);
    assert_eq!(mailbox.from_owner(wake_by(Some(TOKEN)), NOW, || LINK), gone);
    assert_eq!(mailbox.stored().wake, None);
    assert_eq!(
        mailbox.from_owner(wake_by(Some("another")), NOW, || LINK),
        vec![Effect::Store, Effect::Wake("another".into(), None)]
    );
    assert_eq!(mailbox.cannot_wake("another")[1..], gone);
}

#[test]
fn only_tokens_that_fit_an_address_are_kept() {
    let mut mailbox = ready();
    for token in ["", "a/b", "a?b", "a b", &"x".repeat(TOKEN_MOST + 1)] {
        assert_eq!(
            mailbox.from_owner(wake_by(Some(token)), NOW, || LINK),
            vec![],
            "{token}"
        );
    }
    mailbox.from_owner(wake_by(Some(TOKEN)), NOW, || LINK);
    assert_eq!(
        mailbox.from_owner(wake_by(Some(TOKEN)), NOW, || LINK),
        vec![]
    );
    assert_eq!(
        mailbox.from_owner(wake_by(None), NOW, || LINK),
        vec![Effect::Store]
    );
    assert_eq!(mailbox.stored().wake, None);
}

#[test]
fn mailboxes_stored_before_phones_were_woken_still_open() {
    let stored = to_text(ready().stored());
    assert!(!stored.contains("wake"), "{stored}");
    assert_eq!(
        from_text::<Stored>(&stored).as_ref(),
        Some(ready().stored())
    );
}

#[test]
fn an_iphone_is_not_rung_to_try_its_token() {
    let mut mailbox = ready();
    assert_eq!(
        mailbox.from_owner(wake_by(Some("apple:00ff")), NOW, || LINK),
        vec![Effect::Store]
    );
}
