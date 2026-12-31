use super::*;
use call_mailbox::{LinkId, MailboxId};

const SECRET: Secret = Secret([5; 16]);
const CALL: CallId = CallId(0xabc);
const UNIX: u64 = 1_800_000_000;

fn link() -> CallLink {
    CallLink {
        mailbox: MailboxId([1; 10]),
        link: LinkId([2; 10]),
        secret: SECRET,
    }
}

fn secs(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

fn phase(calls: &Calls) -> Option<Phase> {
    calls.call().map(|call| call.phase)
}

fn ringing_from(name: &str, secret: &Secret) -> ToCaller {
    ToCaller::Call {
        call: CALL,
        message: CallMessage::Ringing {
            name: name.into(),
            proof: proof::make(secret, Purpose::Ringing, CALL, name, UNIX),
        },
    }
}

fn from_maker(message: CallMessage) -> ToCaller {
    ToCaller::Call {
        call: CALL,
        message,
    }
}

fn to_maker(message: CallMessage) -> Out {
    Out::Caller(FromCaller::Call {
        call: CALL,
        message,
    })
}

fn to_caller(call: CallId, message: CallMessage) -> Out {
    Out::Owner(FromOwner::Call { call, message })
}

fn ring_proof(call: CallId, name: &str) -> String {
    proof::make(&SECRET, Purpose::Ring, call, name, UNIX)
}

/// A call this side made, ringing at the maker's since second 1.
fn calling_out() -> Calls {
    let mut calls = Calls::new("Linux Desktop".into());
    calls.open(link(), CALL, secs(0));
    calls.dialled(CALL, true, secs(0), UNIX);
    calls.their_mailbox_said(ringing_from("Mac mini", &SECRET), secs(1), UNIX);
    calls.drain();
    calls
}

/// A call rung here at second 0.
fn rung_here() -> Calls {
    let mut calls = Calls::new("Mac mini".into());
    let proof = ring_proof(CALL, "Linux Desktop");
    calls.rung(CALL, Some(SECRET), "Linux Desktop", &proof, secs(0), UNIX);
    calls.drain();
    calls
}

#[test]
fn a_call_out_dials_rings_and_proves_itself() {
    let mut calls = Calls::new("Linux Desktop".into());
    calls.open(link(), CALL, secs(0));
    assert_eq!(calls.drain(), vec![Out::Dial(CALL, link())]);
    assert_eq!(phase(&calls), Some(Phase::Calling));
    assert!(calls.wants_line(CALL));
    calls.dialled(CALL, true, secs(0), UNIX);
    let out = calls.drain();
    let [
        Out::Caller(FromCaller::Ring {
            call,
            name,
            proof,
            preview: false,
        }),
    ] = out.as_slice()
    else {
        panic!("{out:?}");
    };
    assert_eq!((*call, name.as_str()), (CALL, "Linux Desktop"));
    assert!(proof::check(
        &SECRET,
        Purpose::Ring,
        CALL,
        name,
        proof,
        UNIX
    ));
    calls.their_mailbox_said(ringing_from("Mac mini", &SECRET), secs(1), UNIX);
    let call = calls.call().unwrap();
    assert_eq!(
        (call.phase, call.name.as_str()),
        (Phase::Ringing, "Mac mini")
    );
    assert!(call.outgoing);
}

#[test]
fn ringing_without_the_secret_is_ignored() {
    let mut calls = Calls::new("Linux Desktop".into());
    calls.open(link(), CALL, secs(0));
    calls.dialled(CALL, true, secs(0), UNIX);
    calls.their_mailbox_said(ringing_from("Mac mini", &Secret([6; 16])), secs(1), UNIX);
    assert_eq!(phase(&calls), Some(Phase::Calling));
    assert_eq!(calls.call().unwrap().name, "");
}

#[test]
fn an_answered_call_says_it_is_there_and_hangs_up() {
    let mut calls = calling_out();
    calls.their_mailbox_said(from_maker(CallMessage::Accept), secs(1), UNIX);
    assert_eq!(phase(&calls), Some(Phase::InCall));
    calls.step(secs(2));
    assert_eq!(calls.drain(), vec![to_maker(CallMessage::Alive)]);
    calls.step(secs(3));
    assert_eq!(calls.drain(), vec![]);
    calls.step(secs(4));
    assert_eq!(calls.drain(), vec![to_maker(CallMessage::Alive)]);
    calls.leave();
    assert_eq!(
        calls.drain(),
        vec![
            to_maker(CallMessage::HangUp),
            Out::HangUpLine,
            Out::StopPeer
        ]
    );
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::Left)));
}

#[test]
fn an_unheard_call_goes_quiet_then_is_lost() {
    let mut calls = calling_out();
    calls.their_mailbox_said(from_maker(CallMessage::Accept), secs(1), UNIX);
    calls.step(secs(6));
    assert!(calls.call().unwrap().quiet);
    calls.their_mailbox_said(from_maker(CallMessage::Alive), secs(7), UNIX);
    calls.step(secs(7));
    assert!(!calls.call().unwrap().quiet);
    calls.drain();
    calls.step(secs(17));
    assert_eq!(
        calls.drain(),
        vec![
            to_maker(CallMessage::HangUp),
            Out::HangUpLine,
            Out::StopPeer
        ]
    );
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::Lost)));
}

#[test]
fn a_mailbox_refusing_says_why() {
    for (why, ended) in [
        (Refusal::Closed, Ended::Unavailable),
        (Refusal::Busy, Ended::Busy),
        (Refusal::Away, Ended::Unreachable),
    ] {
        let mut calls = Calls::new("Linux Desktop".into());
        calls.open(link(), CALL, secs(0));
        calls.dialled(CALL, true, secs(0), UNIX);
        calls.drain();
        calls.their_mailbox_said(ToCaller::Refused { why }, secs(0), UNIX);
        assert_eq!(phase(&calls), Some(Phase::Ended(ended)));
        assert_eq!(calls.drain(), vec![Out::HangUpLine]);
    }
}

#[test]
fn a_maker_that_never_rings_is_unreachable() {
    let mut calls = Calls::new("Linux Desktop".into());
    calls.open(link(), CALL, secs(0));
    calls.dialled(CALL, true, secs(0), UNIX);
    calls.drain();
    calls.step(secs(19));
    assert_eq!(calls.drain(), vec![]);
    calls.step(secs(20));
    assert_eq!(
        calls.drain(),
        vec![to_maker(CallMessage::Cancel), Out::HangUpLine]
    );
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::Unreachable)));
}

#[test]
fn a_line_that_will_not_open_is_unreachable() {
    let mut calls = Calls::new("Linux Desktop".into());
    calls.open(link(), CALL, secs(0));
    calls.drain();
    calls.dialled(CALL, false, secs(1), UNIX);
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::Unreachable)));
    assert_eq!(calls.drain(), vec![]);
    assert!(!calls.wants_line(CALL));
}

#[test]
fn a_ring_nobody_answers_gives_up() {
    let mut calls = calling_out();
    for second in [9, 18, 27] {
        calls.their_mailbox_said(from_maker(CallMessage::Alive), secs(second), UNIX);
        calls.step(secs(second));
    }
    calls.drain();
    calls.step(secs(31));
    assert_eq!(
        calls.drain(),
        vec![
            to_maker(CallMessage::Cancel),
            Out::HangUpLine,
            Out::StopPeer
        ]
    );
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::NoAnswer)));
}

#[test]
fn the_makers_answers_end_the_call() {
    for (message, ended) in [
        (CallMessage::Decline, Ended::Declined),
        (CallMessage::Busy, Ended::Busy),
        (CallMessage::HangUp, Ended::HungUp),
        (CallMessage::Cancel, Ended::Unreachable),
    ] {
        let mut calls = calling_out();
        calls.their_mailbox_said(from_maker(message), secs(2), UNIX);
        assert_eq!(phase(&calls), Some(Phase::Ended(ended)));
        assert_eq!(calls.drain(), vec![Out::HangUpLine, Out::StopPeer]);
    }
}

#[test]
fn a_line_closing_ends_the_call() {
    let mut calls = calling_out();
    calls.their_mailbox_said(from_maker(CallMessage::Accept), secs(1), UNIX);
    calls.line_closed(CALL);
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::Lost)));
    assert_eq!(calls.drain(), vec![Out::StopPeer]);
}

#[test]
fn a_ring_with_its_proof_rings_here_and_this_side_proves_itself() {
    let mut calls = Calls::new("Mac mini".into());
    let proof = ring_proof(CALL, "Linux Desktop");
    calls.rung(CALL, Some(SECRET), "Linux Desktop", &proof, secs(0), UNIX);
    let call = calls.call().unwrap();
    assert_eq!(
        (call.phase, call.name.as_str()),
        (Phase::Incoming, "Linux Desktop")
    );
    assert!(!call.outgoing);
    let out = calls.drain();
    let [
        Out::Owner(FromOwner::Call {
            call,
            message: CallMessage::Ringing { name, proof },
        }),
    ] = out.as_slice()
    else {
        panic!("{out:?}");
    };
    assert_eq!((*call, name.as_str()), (CALL, "Mac mini"));
    assert!(proof::check(
        &SECRET,
        Purpose::Ringing,
        CALL,
        name,
        proof,
        UNIX
    ));
}

#[test]
fn a_ring_without_a_good_proof_is_cancelled() {
    let mut calls = Calls::new("Mac mini".into());
    let proof = ring_proof(CALL, "Linux Desktop");
    calls.rung(CALL, None, "Linux Desktop", &proof, secs(0), UNIX);
    calls.rung(CALL, Some(SECRET), "Someone Else", &proof, secs(0), UNIX);
    calls.rung(
        CALL,
        Some(Secret([6; 16])),
        "Linux Desktop",
        &proof,
        secs(0),
        UNIX,
    );
    assert_eq!(calls.drain(), vec![to_caller(CALL, CallMessage::Cancel); 3]);
    assert_eq!(calls.call(), None);
}

#[test]
fn a_ring_sent_again_rings_nothing() {
    let mut calls = rung_here();
    calls.leave();
    calls.dismiss();
    calls.drain();
    let proof = ring_proof(CALL, "Linux Desktop");
    calls.rung(
        CALL,
        Some(SECRET),
        "Linux Desktop",
        &proof,
        secs(5),
        UNIX + 5,
    );
    assert_eq!(calls.drain(), vec![to_caller(CALL, CallMessage::Cancel)]);
    assert_eq!(calls.call(), None);
}

#[test]
fn a_ring_during_a_call_is_busy() {
    let mut calls = rung_here();
    let other = CallId(0xdef);
    calls.rung(
        other,
        Some(SECRET),
        "Pi",
        &ring_proof(other, "Pi"),
        secs(1),
        UNIX,
    );
    assert_eq!(calls.drain(), vec![to_caller(other, CallMessage::Busy)]);
    assert_eq!(calls.call().unwrap().id, CALL);
}

#[test]
fn answering_takes_the_call() {
    let mut calls = rung_here();
    calls.answer(true, secs(1));
    assert_eq!(calls.drain(), vec![to_caller(CALL, CallMessage::Accept)]);
    assert_eq!(phase(&calls), Some(Phase::InCall));
    calls.step(secs(2));
    assert_eq!(calls.drain(), vec![to_caller(CALL, CallMessage::Alive)]);
    calls.heard_from_caller(CALL, CallMessage::HangUp, secs(3), UNIX);
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::HungUp)));
    assert_eq!(calls.drain(), vec![]);
}

#[test]
fn declining_says_so() {
    let mut calls = rung_here();
    calls.answer(false, secs(1));
    assert_eq!(calls.drain(), vec![to_caller(CALL, CallMessage::Decline)]);
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::Left)));
}

#[test]
fn a_caller_giving_up_or_going_is_missed_or_lost() {
    let mut calls = rung_here();
    calls.heard_from_caller(CALL, CallMessage::Cancel, secs(1), UNIX);
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::Missed)));

    let mut calls = rung_here();
    calls.caller_left(CALL);
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::Missed)));

    let mut calls = rung_here();
    calls.answer(true, secs(1));
    calls.caller_left(CALL);
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::Lost)));
}

#[test]
fn an_unheard_caller_is_missed() {
    let mut calls = rung_here();
    calls.step(secs(9));
    calls.drain();
    calls.step(secs(10));
    assert_eq!(calls.drain(), vec![to_caller(CALL, CallMessage::Decline)]);
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::Missed)));
}

#[test]
fn one_call_at_a_time_and_dismissed_once_over() {
    let mut calls = rung_here();
    calls.open(link(), CallId(1), secs(1));
    assert_eq!(calls.drain(), vec![]);
    calls.dismiss();
    assert_eq!(calls.call().unwrap().id, CALL);
    calls.leave();
    calls.dismiss();
    assert_eq!(calls.call(), None);
}

fn offer_with(secret: &Secret) -> CallMessage {
    CallMessage::Offer {
        sdp: "offer".into(),
        proof: proof::make(secret, Purpose::Offer, CALL, "offer", UNIX),
    }
}

fn answer_with(secret: &Secret, purpose: Purpose) -> CallMessage {
    CallMessage::Answer {
        sdp: "answer".into(),
        proof: proof::make(secret, purpose, CALL, "answer", UNIX),
    }
}

#[test]
fn the_caller_offers_once_rung_and_takes_one_proven_answer() {
    let mut calls = Calls::new("Linux Desktop".into());
    calls.open(link(), CALL, secs(0));
    calls.dialled(CALL, true, secs(0), UNIX);
    calls.drain();
    calls.their_mailbox_said(ringing_from("Mac mini", &SECRET), secs(1), UNIX);
    assert_eq!(calls.drain(), vec![Out::StartPeer(CALL, None)]);
    calls.described(CALL, "offer".into(), UNIX);
    let out = calls.drain();
    let [
        Out::Caller(FromCaller::Call {
            message: CallMessage::Offer { sdp, proof },
            ..
        }),
    ] = out.as_slice()
    else {
        panic!("{out:?}");
    };
    assert_eq!(sdp, "offer");
    assert!(proof::check(
        &SECRET,
        Purpose::Offer,
        CALL,
        "offer",
        proof,
        UNIX
    ));
    calls.described(CALL, "again".into(), UNIX);
    assert_eq!(calls.drain(), vec![]);

    calls.their_mailbox_said(from_maker(CallMessage::Accept), secs(2), UNIX);
    for forged in [
        answer_with(&Secret([6; 16]), Purpose::Answer),
        answer_with(&SECRET, Purpose::Offer),
    ] {
        calls.their_mailbox_said(from_maker(forged), secs(2), UNIX);
    }
    assert_eq!(calls.drain(), vec![]);
    let answer = answer_with(&SECRET, Purpose::Answer);
    calls.their_mailbox_said(from_maker(answer.clone()), secs(2), UNIX);
    assert_eq!(calls.drain(), vec![Out::PeerAnswer("answer".into())]);
    calls.their_mailbox_said(from_maker(answer), secs(2), UNIX);
    assert_eq!(calls.drain(), vec![]);

    calls.media_is(CALL, MediaState::Connected);
    assert_eq!(calls.call().unwrap().media, MediaState::Connected);
    calls.leave();
    assert_eq!(
        calls.drain(),
        vec![
            to_maker(CallMessage::HangUp),
            Out::HangUpLine,
            Out::StopPeer
        ]
    );
    calls.media_is(CALL, MediaState::Failed);
    assert_eq!(calls.call().unwrap().media, MediaState::Connected);
}

#[test]
fn the_maker_answers_a_proven_offer_once_it_takes_the_call() {
    let mut calls = rung_here();
    calls.heard_from_caller(CALL, offer_with(&Secret([6; 16])), secs(1), UNIX);
    calls.heard_from_caller(CALL, offer_with(&SECRET), secs(1), UNIX);
    assert_eq!(calls.drain(), vec![]);
    calls.answer(true, secs(2));
    assert_eq!(
        calls.drain(),
        vec![
            to_caller(CALL, CallMessage::Accept),
            Out::StartPeer(CALL, Some("offer".into()))
        ]
    );
    calls.described(CALL, "answer".into(), UNIX);
    let out = calls.drain();
    let [
        Out::Owner(FromOwner::Call {
            message: CallMessage::Answer { sdp, proof },
            ..
        }),
    ] = out.as_slice()
    else {
        panic!("{out:?}");
    };
    assert_eq!(sdp, "answer");
    assert!(proof::check(
        &SECRET,
        Purpose::Answer,
        CALL,
        "answer",
        proof,
        UNIX
    ));
    calls.heard_from_caller(CALL, CallMessage::HangUp, secs(3), UNIX);
    assert_eq!(calls.drain(), vec![Out::StopPeer]);
}

#[test]
fn an_offer_after_the_call_is_taken_starts_at_once_and_a_declined_one_never() {
    let mut calls = rung_here();
    calls.answer(true, secs(1));
    calls.drain();
    calls.heard_from_caller(CALL, offer_with(&SECRET), secs(2), UNIX);
    assert_eq!(
        calls.drain(),
        vec![Out::StartPeer(CALL, Some("offer".into()))]
    );

    let mut calls = rung_here();
    calls.heard_from_caller(CALL, offer_with(&SECRET), secs(1), UNIX);
    calls.answer(false, secs(2));
    assert_eq!(calls.drain(), vec![to_caller(CALL, CallMessage::Decline)]);
}

fn preview(calls: &Calls) -> Preview {
    calls.call().unwrap().preview
}

#[test]
fn a_ring_lets_a_preview_only_when_the_person_does() {
    for permit in [false, true] {
        let mut calls = Calls::new("Linux Desktop".into());
        calls.open(link(), CALL, secs(0));
        calls.permit_preview(permit);
        assert_eq!(calls.drain(), vec![Out::Dial(CALL, link())]);
        calls.dialled(CALL, true, secs(0), UNIX);
        let out = calls.drain();
        let [Out::Caller(FromCaller::Ring { preview, .. })] = out.as_slice() else {
            panic!("{out:?}");
        };
        assert_eq!(*preview, permit);
    }
}

#[test]
fn a_caller_answers_a_preview_as_the_person_lets_it() {
    let mut calls = calling_out();
    calls.their_mailbox_said(from_maker(CallMessage::Preview), secs(2), UNIX);
    assert_eq!(calls.drain(), vec![to_maker(CallMessage::NoPreview)]);
    assert_eq!(preview(&calls), Preview::Off);
    assert!(!calls.may_send());

    let mut calls = Calls::new("Linux Desktop".into());
    calls.open(link(), CALL, secs(0));
    calls.permit_preview(true);
    calls.dialled(CALL, true, secs(0), UNIX);
    calls.their_mailbox_said(ringing_from("Mac mini", &SECRET), secs(1), UNIX);
    calls.drain();
    assert!(!calls.may_send());
    calls.their_mailbox_said(from_maker(CallMessage::Preview), secs(2), UNIX);
    assert_eq!(calls.drain(), vec![to_maker(CallMessage::Previewing)]);
    assert_eq!(preview(&calls), Preview::Running);
    assert!(calls.may_send());
    calls.their_mailbox_said(from_maker(CallMessage::Accept), secs(3), UNIX);
    assert_eq!(phase(&calls), Some(Phase::InCall));
    assert_eq!(preview(&calls), Preview::Off);
    assert!(calls.may_send());
    // Answered, there is no preview left to ask for.
    calls.their_mailbox_said(from_maker(CallMessage::Preview), secs(4), UNIX);
    assert_eq!(calls.drain(), vec![]);
}

#[test]
fn the_person_can_stop_a_preview_and_let_it_run_again() {
    let mut calls = Calls::new("Linux Desktop".into());
    calls.open(link(), CALL, secs(0));
    calls.permit_preview(true);
    calls.dialled(CALL, true, secs(0), UNIX);
    calls.their_mailbox_said(ringing_from("Mac mini", &SECRET), secs(1), UNIX);
    calls.their_mailbox_said(from_maker(CallMessage::Preview), secs(2), UNIX);
    calls.drain();
    calls.permit_preview(false);
    assert_eq!(calls.drain(), vec![to_maker(CallMessage::NoPreview)]);
    assert_eq!(preview(&calls), Preview::Off);
    assert!(!calls.may_send());
    calls.permit_preview(true);
    assert_eq!(calls.drain(), vec![to_maker(CallMessage::Previewing)]);
    assert!(calls.may_send());
    // A ring that went without it can't let one later.
    let mut calls = calling_out();
    assert!(!calls.call().unwrap().may_permit);
    calls.permit_preview(true);
    assert_eq!(calls.drain(), vec![]);
    assert!(!calls.call().unwrap().permits);
}

#[test]
fn a_preview_turned_off_before_the_maker_asks_is_refused_then_let_run() {
    let mut calls = Calls::new("Linux Desktop".into());
    calls.open(link(), CALL, secs(0));
    calls.permit_preview(true);
    calls.dialled(CALL, true, secs(0), UNIX);
    calls.their_mailbox_said(ringing_from("Mac mini", &SECRET), secs(1), UNIX);
    calls.permit_preview(false);
    calls.drain();
    calls.their_mailbox_said(from_maker(CallMessage::Preview), secs(2), UNIX);
    assert_eq!(calls.drain(), vec![to_maker(CallMessage::NoPreview)]);
    calls.permit_preview(true);
    assert_eq!(calls.drain(), vec![to_maker(CallMessage::Previewing)]);
    assert_eq!(preview(&calls), Preview::Running);
    calls.leave();
    calls.drain();
    let call = calls.call().unwrap();
    assert_eq!((call.preview, call.may_permit), (Preview::Off, false));
    assert!(!calls.may_send());
}

#[test]
fn the_maker_asks_once_and_answers_the_offer_as_the_preview_starts() {
    let mut calls = rung_here();
    calls.ask_preview(CallId(1));
    assert_eq!(calls.drain(), vec![]);
    calls.ask_preview(CALL);
    assert_eq!(calls.drain(), vec![to_caller(CALL, CallMessage::Preview)]);
    assert_eq!(preview(&calls), Preview::Asked);
    calls.ask_preview(CALL);
    assert_eq!(calls.drain(), vec![]);
    calls.heard_from_caller(CALL, offer_with(&SECRET), secs(1), UNIX);
    assert_eq!(calls.drain(), vec![]);
    calls.heard_from_caller(CALL, CallMessage::Previewing, secs(1), UNIX);
    assert_eq!(
        calls.drain(),
        vec![Out::StartPeer(CALL, Some("offer".into()))]
    );
    assert_eq!(preview(&calls), Preview::Running);
    // The maker sends nothing until it answers.
    assert!(!calls.may_send());
    calls.answer(true, secs(2));
    assert_eq!(calls.drain(), vec![to_caller(CALL, CallMessage::Accept)]);
    assert_eq!(preview(&calls), Preview::Off);
    assert!(calls.may_send());
}

#[test]
fn an_offer_after_the_preview_starts_is_answered_at_once() {
    let mut calls = rung_here();
    calls.ask_preview(CALL);
    calls.heard_from_caller(CALL, CallMessage::Previewing, secs(1), UNIX);
    calls.drain();
    calls.heard_from_caller(CALL, offer_with(&SECRET), secs(1), UNIX);
    assert_eq!(
        calls.drain(),
        vec![Out::StartPeer(CALL, Some("offer".into()))]
    );
    // The caller stops it: the maker no longer shows it, and keeps the call ringing.
    calls.heard_from_caller(CALL, CallMessage::NoPreview, secs(2), UNIX);
    assert_eq!(preview(&calls), Preview::Off);
    assert_eq!(phase(&calls), Some(Phase::Incoming));
}

#[test]
fn a_preview_not_asked_for_is_not_taken() {
    let mut calls = rung_here();
    calls.heard_from_caller(CALL, offer_with(&SECRET), secs(1), UNIX);
    calls.heard_from_caller(CALL, CallMessage::Previewing, secs(1), UNIX);
    assert_eq!(calls.drain(), vec![]);
    assert_eq!(preview(&calls), Preview::Off);
    calls.answer(true, secs(2));
    assert_eq!(
        calls.drain(),
        vec![
            to_caller(CALL, CallMessage::Accept),
            Out::StartPeer(CALL, Some("offer".into()))
        ]
    );
}

#[test]
fn a_ring_waits_longer_for_a_phone_that_wakes() {
    let mut calls = Calls::new("Linux Desktop".into());
    calls.open(link(), CALL, secs(0));
    calls.dialled(CALL, true, secs(0), UNIX);
    calls.their_mailbox_said(ToCaller::Waking { call: CALL }, secs(0), UNIX);
    calls.step(secs(44));
    assert_eq!(phase(&calls), Some(Phase::Calling));
    calls.step(secs(45));
    assert_eq!(phase(&calls), Some(Phase::Ended(Ended::Unreachable)));
}

#[test]
fn a_mailbox_that_rings_again_hears_again_that_it_rings() {
    let mut calls = rung_here();
    let proof = ring_proof(CALL, "Linux Desktop");
    calls.rung(CALL, Some(SECRET), "Linux Desktop", &proof, secs(1), UNIX);
    assert!(matches!(
        calls.drain().as_slice(),
        [Out::Owner(FromOwner::Call {
            call: CALL,
            message: CallMessage::Ringing { .. },
        })]
    ));
    assert_eq!(phase(&calls), Some(Phase::Incoming));
}
