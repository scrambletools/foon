//! The calls without I/O: ringing a link's maker, and being rung through this side's own mailbox. Each step takes the time since the running thread began, and queues what to send for it to drain.

use std::collections::HashMap;
use std::time::Duration;

use call_mailbox::{
    CallId, CallLink, CallMessage, FromCaller, FromOwner, Refusal, Relay, Secret, ToCaller,
};

use crate::peer::MediaState;
use crate::proof::{self, PROOF_AGE, Purpose};
use crate::{Call, Ended, Phase, Preview, name_shown};

/// How long a ring waits for the maker's app to say it rings before the maker counts as unreachable.
const RINGING_WAIT: Duration = Duration::from_secs(20);

/// The same while the maker's phone is woken for the ring.
const WAKING_WAIT: Duration = Duration::from_secs(45);

/// How long a call rings before the caller gives up.
const RING_FOR: Duration = Duration::from_secs(30);

/// How often each side says it is there while the call rings and lasts, and how long unheard before the call is lost.
const ALIVE_EVERY: Duration = Duration::from_secs(2);
const LOST_AFTER: Duration = Duration::from_secs(10);

/// How long the other side may go unheard in a call before the call shows it.
const QUIET_AFTER: Duration = Duration::from_secs(5);

/// What the running thread does for the calls, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Out {
    /// To this side's own mailbox.
    Owner(FromOwner),
    /// Opens a line to the mailbox of the link's maker, for the call.
    Dial(CallId, CallLink),
    /// On the line to the other side's mailbox.
    Caller(FromCaller),
    /// Closes the line to the other side's mailbox once what was sent on it has gone.
    HangUpLine,
    /// Starts the call's sound and picture: offering, or answering the caller's offer.
    StartPeer(CallId, Option<String>),
    /// Gives the call's sound and picture the maker's answer.
    PeerAnswer(String),
    /// Stops the call's sound and picture.
    StopPeer,
}

/// The call under way, or the last, until the app lets it go.
#[derive(Debug, Clone)]
struct Current {
    call: Call,
    /// The secret of the link the call goes through, which both sides hold.
    secret: Secret,
    /// For a call this side made, its line to the other side's mailbox is up.
    line: bool,
    /// When the phase began, the other side was last heard, and this side last said it is there.
    since: Duration,
    heard: Duration,
    alive: Option<Duration>,
    /// For a call rung here, the caller's offer until the call is answered.
    offer: Option<String>,
    /// The call's sound and picture have started, this side said its description, and for a call made here, the maker answered it.
    peer: bool,
    described: bool,
    answered: bool,
    /// The maker's app asked to see and hear the caller while it rings.
    asked: bool,
    /// The maker's phone is being woken for the ring.
    waking: bool,
}

pub(crate) struct Calls {
    /// The name this side calls and answers as.
    name: String,
    current: Option<Current>,
    /// The calls rung lately, by when in seconds since 1970, so a ring sent again rings nothing.
    seen: HashMap<CallId, u64>,
    /// The relays a mailbox gave for a call, which come before the call rings here.
    relays: Option<(CallId, Vec<Relay>)>,
    out: Vec<Out>,
}

impl Calls {
    pub(crate) fn new(name: String) -> Calls {
        Calls {
            name,
            current: None,
            seen: HashMap::new(),
            relays: None,
            out: Vec::new(),
        }
    }

    /// What to send now.
    pub(crate) fn drain(&mut self) -> Vec<Out> {
        std::mem::take(&mut self.out)
    }

    /// Keeps the relays a mailbox gave for `call`, for its sound and picture.
    pub(crate) fn give_relays(&mut self, call: CallId, relays: Vec<Relay>) {
        self.relays = Some((call, relays));
    }

    /// The relays given for `call`, if any.
    pub(crate) fn relays_for(&self, call: CallId) -> Vec<Relay> {
        self.relays
            .as_ref()
            .filter(|(given, _)| *given == call)
            .map(|(_, relays)| relays.clone())
            .unwrap_or_default()
    }

    /// The call, as the app shows it.
    pub(crate) fn call(&self) -> Option<Call> {
        self.current.as_ref().map(|current| current.call.clone())
    }

    fn busy(&self) -> bool {
        self.current
            .as_ref()
            .is_some_and(|current| !matches!(current.call.phase, Phase::Ended(_)))
    }

    /// The call under way, if it is `call` and goes `outgoing`.
    fn live(&mut self, call: CallId, outgoing: bool) -> Option<&mut Current> {
        self.current.as_mut().filter(|current| {
            current.call.id == call
                && current.call.outgoing == outgoing
                && !matches!(current.call.phase, Phase::Ended(_))
        })
    }

    /// Rings the maker of `link`, as `call`.
    pub(crate) fn open(&mut self, link: CallLink, call: CallId, now: Duration) {
        if self.busy() {
            return;
        }
        self.current = Some(Current {
            call: Call {
                id: call,
                name: String::new(),
                outgoing: true,
                phase: Phase::Calling,
                quiet: false,
                media: MediaState::Waiting,
                preview: Preview::Off,
                permits: false,
                may_permit: true,
            },
            secret: link.secret,
            line: false,
            since: now,
            heard: now,
            alive: None,
            offer: None,
            peer: false,
            described: false,
            asked: false,
            waking: false,
            answered: false,
        });
        self.out.push(Out::Dial(call, link));
    }

    /// Whether `call` still waits for its line.
    pub(crate) fn wants_line(&self, call: CallId) -> bool {
        self.current.as_ref().is_some_and(|current| {
            current.call.id == call
                && current.call.outgoing
                && current.call.phase == Phase::Calling
                && !current.line
        })
    }

    /// The line for `call` is up, or could not be opened.
    pub(crate) fn dialled(&mut self, call: CallId, up: bool, now: Duration, unix: u64) {
        if !self.wants_line(call) {
            return;
        }
        if !up {
            self.end(Ended::Unreachable);
            return;
        }
        let name = self.name.clone();
        let Some(current) = self.live(call, true) else {
            return;
        };
        current.line = true;
        current.since = now;
        // A ring that doesn't let a preview can't let one later.
        let preview = current.call.permits;
        current.call.may_permit = preview;
        let proof = proof::make(&current.secret, Purpose::Ring, call, &name, unix);
        self.out.push(Out::Caller(FromCaller::Ring {
            call,
            name,
            proof,
            preview,
        }));
    }

    /// The other side's mailbox said something on this side's line to it.
    pub(crate) fn their_mailbox_said(&mut self, message: ToCaller, now: Duration, unix: u64) {
        match message {
            ToCaller::Refused { why } => {
                let Some(current) = self.current.as_ref() else {
                    return;
                };
                if current.call.outgoing && current.call.phase == Phase::Calling {
                    self.end(match why {
                        Refusal::Closed => Ended::Unavailable,
                        Refusal::Busy => Ended::Busy,
                        Refusal::Away => Ended::Unreachable,
                    });
                }
            }
            ToCaller::Call { call, message } => self.heard_from_maker(call, message, now, unix),
            ToCaller::OwnerLeft { .. } => {}
            ToCaller::Relays { call, relays } => self.give_relays(call, relays),
            ToCaller::Waking { call } => {
                if let Some(current) = self.live(call, true) {
                    current.waking = true;
                }
            }
        }
    }

    fn heard_from_maker(&mut self, call: CallId, message: CallMessage, now: Duration, unix: u64) {
        let Some(current) = self.live(call, true) else {
            return;
        };
        let phase = current.call.phase;
        match message {
            CallMessage::Ringing { name, proof } => {
                if phase != Phase::Calling
                    || !proof::check(&current.secret, Purpose::Ringing, call, &name, &proof, unix)
                {
                    return;
                }
                current.call.name = name_shown(&name);
                current.call.phase = Phase::Ringing;
                current.since = now;
                current.heard = now;
                current.peer = true;
                self.out.push(Out::StartPeer(call, None));
            }
            CallMessage::Answer { sdp, proof } => {
                if !current.described
                    || current.answered
                    || !proof::check(&current.secret, Purpose::Answer, call, &sdp, &proof, unix)
                {
                    return;
                }
                current.answered = true;
                self.out.push(Out::PeerAnswer(sdp));
            }
            CallMessage::Accept if phase == Phase::Ringing => {
                current.call.phase = Phase::InCall;
                current.call.preview = Preview::Off;
                current.call.may_permit = false;
                current.since = now;
                current.heard = now;
            }
            // The maker asks for a preview only after it says it rings, and once the call is answered there is none to ask for.
            CallMessage::Preview if phase == Phase::Ringing => {
                current.asked = true;
                let reply = if current.call.permits {
                    current.call.preview = Preview::Running;
                    CallMessage::Previewing
                } else {
                    CallMessage::NoPreview
                };
                self.say(reply);
            }
            CallMessage::Alive => current.heard = now,
            CallMessage::Decline => self.end(Ended::Declined),
            CallMessage::Busy => self.end(Ended::Busy),
            CallMessage::HangUp => self.end(Ended::HungUp),
            CallMessage::Cancel if phase == Phase::InCall => self.end(Ended::Lost),
            CallMessage::Cancel => self.end(Ended::Unreachable),
            CallMessage::Accept
            | CallMessage::Offer { .. }
            | CallMessage::Preview
            | CallMessage::Previewing
            | CallMessage::NoPreview => {}
        }
    }

    /// The line for `call` closed from the far end.
    pub(crate) fn line_closed(&mut self, call: CallId) {
        let Some(current) = self.live(call, true) else {
            return;
        };
        current.line = false;
        let in_call = current.call.phase == Phase::InCall;
        self.end(if in_call {
            Ended::Lost
        } else {
            Ended::Unreachable
        });
    }

    /// Someone rang through this side's mailbox, by the link whose secret is `secret`, if this side made it.
    pub(crate) fn rung(
        &mut self,
        call: CallId,
        secret: Option<Secret>,
        name: &str,
        proof: &str,
        now: Duration,
        unix: u64,
    ) {
        // A mailbox rings again on a new line until it hears from this side.
        if self.live(call, false).is_some() {
            self.say_ringing(unix);
            return;
        }
        self.seen.retain(|_, at| at.abs_diff(unix) <= 2 * PROOF_AGE);
        let genuine = secret.filter(|secret| {
            !self.seen.contains_key(&call)
                && proof::check(secret, Purpose::Ring, call, name, proof, unix)
        });
        let Some(secret) = genuine else {
            self.out.push(Out::Owner(FromOwner::Call {
                call,
                message: CallMessage::Cancel,
            }));
            return;
        };
        self.seen.insert(call, unix);
        if self.busy() {
            self.out.push(Out::Owner(FromOwner::Call {
                call,
                message: CallMessage::Busy,
            }));
            return;
        }
        self.current = Some(Current {
            call: Call {
                id: call,
                name: name_shown(name),
                outgoing: false,
                phase: Phase::Incoming,
                quiet: false,
                media: MediaState::Waiting,
                preview: Preview::Off,
                permits: false,
                may_permit: false,
            },
            secret,
            line: false,
            since: now,
            heard: now,
            alive: Some(now),
            offer: None,
            peer: false,
            described: false,
            asked: false,
            waking: false,
            answered: false,
        });
        self.say_ringing(unix);
    }

    fn say_ringing(&mut self, unix: u64) {
        let name = self.name.clone();
        let Some(current) = self.current.as_ref() else {
            return;
        };
        let (secret, call) = (&current.secret, current.call.id);
        let proof = proof::make(secret, Purpose::Ringing, call, &name, unix);
        self.say(CallMessage::Ringing { name, proof });
    }

    /// The caller said something, through this side's mailbox.
    pub(crate) fn heard_from_caller(
        &mut self,
        call: CallId,
        message: CallMessage,
        now: Duration,
        unix: u64,
    ) {
        let Some(current) = self.live(call, false) else {
            return;
        };
        let incoming = current.call.phase == Phase::Incoming;
        match message {
            CallMessage::Alive => current.heard = now,
            CallMessage::Offer { sdp, proof } => {
                if current.offer.is_some()
                    || current.peer
                    || !proof::check(&current.secret, Purpose::Offer, call, &sdp, &proof, unix)
                {
                    return;
                }
                // While it rings the offer waits for the call to be answered, unless a preview runs.
                if incoming && current.call.preview != Preview::Running {
                    current.offer = Some(sdp);
                } else {
                    current.peer = true;
                    self.out.push(Out::StartPeer(call, Some(sdp)));
                }
            }
            CallMessage::Previewing if incoming && current.asked => {
                current.call.preview = Preview::Running;
                if let Some(offer) = current.offer.take() {
                    current.peer = true;
                    self.out.push(Out::StartPeer(call, Some(offer)));
                }
            }
            CallMessage::NoPreview if incoming && current.asked => {
                current.call.preview = Preview::Off;
            }
            CallMessage::Cancel if incoming => self.end(Ended::Missed),
            CallMessage::Cancel => self.end(Ended::Lost),
            CallMessage::HangUp => self.end(Ended::HungUp),
            _ => {}
        }
    }

    /// The caller's line to this side's mailbox closed.
    pub(crate) fn caller_left(&mut self, call: CallId) {
        let Some(current) = self.live(call, false) else {
            return;
        };
        let incoming = current.call.phase == Phase::Incoming;
        self.end(if incoming { Ended::Missed } else { Ended::Lost });
    }

    /// Answers the call that rings here.
    pub(crate) fn answer(&mut self, accept: bool, now: Duration) {
        let Some(current) = self.current.as_mut() else {
            return;
        };
        if current.call.outgoing || current.call.phase != Phase::Incoming {
            return;
        }
        if accept {
            current.call.phase = Phase::InCall;
            current.call.preview = Preview::Off;
            current.since = now;
            current.heard = now;
            let (call, offer) = (current.call.id, current.offer.take());
            current.peer |= offer.is_some();
            self.say(CallMessage::Accept);
            if let Some(offer) = offer {
                self.out.push(Out::StartPeer(call, Some(offer)));
            }
        } else {
            self.say(CallMessage::Decline);
            self.end(Ended::Left);
        }
    }

    /// For a call made here, whether the person lets the maker see and hear them while it rings: said in the ring if it has not gone yet, and to the maker at once if it asked.
    pub(crate) fn permit_preview(&mut self, permit: bool) {
        let Some(current) = self.current.as_mut().filter(|current| {
            current.call.outgoing
                && current.call.may_permit
                && matches!(current.call.phase, Phase::Calling | Phase::Ringing)
        }) else {
            return;
        };
        if current.call.permits == permit {
            return;
        }
        current.call.permits = permit;
        if !current.asked {
            return;
        }
        let running = current.call.preview == Preview::Running;
        if permit && !running {
            current.call.preview = Preview::Running;
            self.say(CallMessage::Previewing);
        } else if !permit && running {
            current.call.preview = Preview::Off;
            self.say(CallMessage::NoPreview);
        }
    }

    /// For `call`, which rings here, asks the caller to let this side see and hear it while it rings: only once, for a ring that let it.
    pub(crate) fn ask_preview(&mut self, call: CallId) {
        let Some(current) = self.current.as_mut().filter(|current| {
            current.call.id == call
                && !current.call.outgoing
                && current.call.phase == Phase::Incoming
                && !current.asked
        }) else {
            return;
        };
        current.asked = true;
        current.call.preview = Preview::Asked;
        self.say(CallMessage::Preview);
    }

    /// Whether this side's sound and pictures may go to the call now: once it is answered, and for the caller during a preview it lets run.
    pub(crate) fn may_send(&self) -> bool {
        self.current
            .as_ref()
            .is_some_and(|current| match current.call.phase {
                Phase::InCall => true,
                Phase::Ringing => current.call.outgoing && current.call.preview == Preview::Running,
                _ => false,
            })
    }

    /// Cancels the ring, declines it, or hangs up.
    pub(crate) fn leave(&mut self) {
        let Some(current) = self.current.as_ref() else {
            return;
        };
        let message = match (current.call.outgoing, current.call.phase) {
            (_, Phase::Ended(_)) => return,
            (_, Phase::InCall) => CallMessage::HangUp,
            (false, _) => CallMessage::Decline,
            (true, _) => CallMessage::Cancel,
        };
        self.say(message);
        self.end(Ended::Left);
    }

    /// The call's sound and picture gave this side's description: the offer for the maker, or the answer for the caller.
    pub(crate) fn described(&mut self, call: CallId, sdp: String, unix: u64) {
        let Some(current) = self.current.as_mut().filter(|current| {
            current.call.id == call
                && current.peer
                && !current.described
                && !matches!(current.call.phase, Phase::Ended(_))
        }) else {
            return;
        };
        current.described = true;
        let message = if current.call.outgoing {
            let proof = proof::make(&current.secret, Purpose::Offer, call, &sdp, unix);
            CallMessage::Offer { sdp, proof }
        } else {
            let proof = proof::make(&current.secret, Purpose::Answer, call, &sdp, unix);
            CallMessage::Answer { sdp, proof }
        };
        self.say(message);
    }

    /// How the call's sound and picture get through now.
    pub(crate) fn media_is(&mut self, call: CallId, state: MediaState) {
        if let Some(current) = self.current.as_mut().filter(|current| {
            current.call.id == call
                && current.peer
                && !matches!(current.call.phase, Phase::Ended(_))
        }) {
            current.call.media = state;
        }
    }

    /// Lets the last call go once it is over.
    pub(crate) fn dismiss(&mut self) {
        if !self.busy() {
            self.current = None;
        }
    }

    /// Gives up on a ring or a call that has gone on too long or unheard, and says this side is there.
    pub(crate) fn step(&mut self, now: Duration) {
        let Some(current) = self.current.as_mut() else {
            return;
        };
        let phase = current.call.phase;
        let outgoing = current.call.outgoing;
        let unheard = now.saturating_sub(current.heard);
        let given_up = match phase {
            Phase::Calling
                if now.saturating_sub(current.since)
                    >= if current.waking {
                        WAKING_WAIT
                    } else {
                        RINGING_WAIT
                    } =>
            {
                Some((CallMessage::Cancel, Ended::Unreachable))
            }
            Phase::Ringing if now.saturating_sub(current.since) >= RING_FOR => {
                Some((CallMessage::Cancel, Ended::NoAnswer))
            }
            Phase::Ringing if unheard >= LOST_AFTER => Some((CallMessage::Cancel, Ended::Lost)),
            Phase::Incoming if unheard >= LOST_AFTER => Some((CallMessage::Decline, Ended::Missed)),
            Phase::InCall if unheard >= LOST_AFTER => Some((CallMessage::HangUp, Ended::Lost)),
            _ => None,
        };
        if let Some((message, ended)) = given_up {
            if !(outgoing && phase == Phase::Calling && !current.line) {
                self.say(message);
            }
            self.end(ended);
            return;
        }
        current.call.quiet = phase == Phase::InCall && unheard >= QUIET_AFTER;
        let speaks = matches!(phase, Phase::Ringing | Phase::Incoming | Phase::InCall);
        if speaks
            && current
                .alive
                .is_none_or(|alive| now.saturating_sub(alive) >= ALIVE_EVERY)
        {
            current.alive = Some(now);
            self.say(CallMessage::Alive);
        }
    }

    /// Says `message` to the other side of the call, on whichever way it goes.
    fn say(&mut self, message: CallMessage) {
        let Some(current) = self.current.as_ref() else {
            return;
        };
        let call = current.call.id;
        self.out.push(if current.call.outgoing {
            Out::Caller(FromCaller::Call { call, message })
        } else {
            Out::Owner(FromOwner::Call { call, message })
        });
    }

    fn end(&mut self, ended: Ended) {
        let Some(current) = self.current.as_mut() else {
            return;
        };
        current.call.phase = Phase::Ended(ended);
        current.call.quiet = false;
        current.call.preview = Preview::Off;
        current.call.may_permit = false;
        let peer = std::mem::take(&mut current.peer);
        if current.call.outgoing && current.line {
            current.line = false;
            self.out.push(Out::HangUpLine);
        }
        if peer {
            self.out.push(Out::StopPeer);
        }
    }
}

#[cfg(test)]
mod tests;
