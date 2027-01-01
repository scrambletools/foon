//! A mailbox's logic without I/O: its host feeds it what happens on its connections and does what it answers.

use serde::{Deserialize, Serialize};

use crate::id::{CallId, Key, KeyHash, LinkId};
use crate::message::{
    FromCaller, FromOwner, Link, NAME_MOST, PROOF_MOST, Refusal, TOKEN_MOST, ToCaller, ToOwner,
};

/// What an iPhone's token starts with, before the hex Apple gave its app.
pub const APPLE: &str = "apple:";

/// The most links a mailbox holds at once.
pub const LINKS_MOST: usize = 100;

/// What a mailbox keeps between connections, as its host stores it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stored {
    pub key: KeyHash,
    pub links: Vec<Link>,
    /// What the owner's phone is woken by for a ring.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wake: Option<String>,
    /// The token the push service last said is no more, which the owner's phone may still think good.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gone: Option<String>,
}

/// How the caller's connection stands, which its host keeps with the connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Caller {
    /// Connected through a link, and not yet rung.
    Knocked(LinkId),
    /// Rung, while the owner's phone wakes: the ring is kept until the owner answers it.
    Waking(Ring),
    /// Rung: the call is under way.
    InCall(CallId),
}

/// A ring, as the caller sent it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ring {
    pub call: CallId,
    pub link: LinkId,
    pub name: String,
    pub proof: String,
    pub preview: bool,
}

impl Caller {
    fn call(&self) -> Option<CallId> {
        match self {
            Caller::Knocked(_) => None,
            Caller::Waking(ring) => Some(ring.call),
            Caller::InCall(call) => Some(*call),
        }
    }
}

impl From<Ring> for ToOwner {
    fn from(ring: Ring) -> ToOwner {
        ToOwner::Rung {
            call: ring.call,
            link: ring.link,
            name: ring.name,
            proof: ring.proof,
            preview: ring.preview,
        }
    }
}

/// What the host does after a step, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    ToOwner(ToOwner),
    ToCaller(ToCaller),
    /// Closes the caller's connection, once what was sent to it has gone.
    CloseCaller,
    /// Stores [`Mailbox::stored`] again.
    Store,
    /// Wakes the mailbox at that time, in seconds since 1970, for [`Mailbox::alarm`], or never.
    Alarm(Option<u64>),
    /// The caller's connection now stands so.
    CallerIs(Caller),
    /// Gives both sides relays for the call that rings, as [`ToOwner::Relays`] and [`ToCaller::Relays`], before what follows.
    Relays(CallId),
    /// The call is over, so the relays given for it may go.
    EndRelays(CallId),
    /// Tells the owner the key to be woken by, as [`ToOwner::WakeKey`].
    WakeKey,
    /// Wakes the owner's phone by that token, for a ring or to try the token, or says with [`Mailbox::cannot_wake`] that the token is no more.
    Wake(String, Option<CallId>),
}

/// One mailbox: its links, whether its owner's app is connected, and the caller's connection.
#[derive(Debug, Clone)]
pub struct Mailbox {
    stored: Stored,
    owner: bool,
    caller: Option<Caller>,
}

impl Mailbox {
    /// A new mailbox that `key` opens, with no links and nobody connected.
    pub fn new(key: &Key) -> Mailbox {
        Mailbox::restore(
            Stored {
                key: key.hash(),
                links: Vec::new(),
                wake: None,
                gone: None,
            },
            false,
            None,
        )
    }

    /// A mailbox as stored, with the connections its host still holds.
    pub fn restore(stored: Stored, owner: bool, caller: Option<Caller>) -> Mailbox {
        Mailbox {
            stored,
            owner,
            caller,
        }
    }

    pub fn stored(&self) -> &Stored {
        &self.stored
    }

    pub fn caller(&self) -> Option<&Caller> {
        self.caller.as_ref()
    }

    /// Whether `key` opens the mailbox to its owner.
    pub fn opens_for(&self, key: &Key) -> bool {
        key.hash() == self.stored.key
    }

    /// The owner's app connected, in place of any connection it had before, and hears again of a ring it was woken for.
    pub fn owner_came(&mut self) -> Vec<Effect> {
        self.owner = true;
        match &self.caller {
            Some(Caller::Waking(ring)) => vec![
                Effect::Relays(ring.call),
                Effect::ToOwner(ring.clone().into()),
            ],
            _ => Vec::new(),
        }
    }

    /// The owner's connection closed.
    pub fn owner_left(&mut self) -> Vec<Effect> {
        self.owner = false;
        match self.caller {
            Some(Caller::InCall(call)) => vec![Effect::ToCaller(ToCaller::OwnerLeft { call })],
            _ => Vec::new(),
        }
    }

    /// Someone opened `link` at `now`: the mailbox takes the connection, or says why not before its host closes it.
    pub fn knock(&mut self, link: LinkId, now: u64) -> Result<Vec<Effect>, Refusal> {
        if !self.is_open(link, now) {
            return Err(Refusal::Closed);
        }
        if self.caller.is_some() {
            return Err(Refusal::Busy);
        }
        if !self.owner && self.stored.wake.is_none() {
            return Err(Refusal::Away);
        }
        let caller = Caller::Knocked(link);
        self.caller = Some(caller.clone());
        Ok(vec![Effect::CallerIs(caller)])
    }

    /// The caller said something.
    pub fn from_caller(&mut self, message: FromCaller) -> Vec<Effect> {
        match (&self.caller, message) {
            (
                Some(Caller::Knocked(link)),
                FromCaller::Ring {
                    call,
                    name,
                    proof,
                    preview,
                },
            ) => {
                let link = *link;
                if name.len() > NAME_MOST || proof.len() > PROOF_MOST {
                    self.caller = None;
                    return vec![Effect::CloseCaller];
                }
                let ring = Ring {
                    call,
                    link,
                    name,
                    proof,
                    preview,
                };
                match self.stored.wake.clone() {
                    Some(token) => self.ring_and_wake(ring, token),
                    None if self.owner => {
                        self.caller = Some(Caller::InCall(call));
                        vec![
                            Effect::CallerIs(Caller::InCall(call)),
                            Effect::Relays(call),
                            Effect::ToOwner(ring.into()),
                        ]
                    }
                    None => self.away(),
                }
            }
            (Some(caller), FromCaller::Call { call, message }) if caller.call() == Some(call) => {
                let ends = message.ends();
                let mut effects = vec![Effect::ToOwner(ToOwner::Call { call, message })];
                if ends {
                    self.caller = None;
                    effects.extend([Effect::CloseCaller, Effect::EndRelays(call)]);
                }
                effects
            }
            _ => Vec::new(),
        }
    }

    /// Rings the owner's phone and wakes it, connected or not: a line to a sleeping phone can look open long after the phone stopped listening.
    fn ring_and_wake(&mut self, ring: Ring, token: String) -> Vec<Effect> {
        let call = ring.call;
        let caller = Caller::Waking(ring.clone());
        self.caller = Some(caller.clone());
        let mut effects = vec![
            Effect::CallerIs(caller),
            Effect::ToCaller(ToCaller::Waking { call }),
        ];
        if self.owner {
            effects.extend([Effect::Relays(call), Effect::ToOwner(ring.into())]);
        }
        effects.push(Effect::Wake(token, Some(call)));
        effects
    }

    fn away(&mut self) -> Vec<Effect> {
        self.caller = None;
        vec![
            Effect::ToCaller(ToCaller::Refused { why: Refusal::Away }),
            Effect::CloseCaller,
        ]
    }

    /// The push service no longer knows `token`: it goes, and so does a ring that only waits for it, and the owner is to get another.
    pub fn cannot_wake(&mut self, token: &str) -> Vec<Effect> {
        if self.stored.wake.as_deref() != Some(token) {
            return Vec::new();
        }
        self.stored.gone = self.stored.wake.take();
        let mut effects = vec![Effect::Store];
        if self.owner {
            effects.push(Effect::ToOwner(ToOwner::WakeGone));
        } else if matches!(self.caller, Some(Caller::Waking(_))) {
            effects.extend(self.away());
        }
        effects
    }

    /// The caller's connection closed.
    pub fn caller_left(&mut self) -> Vec<Effect> {
        match self.caller.take().and_then(|caller| caller.call()) {
            Some(call) => vec![
                Effect::ToOwner(ToOwner::CallerLeft { call }),
                Effect::EndRelays(call),
            ],
            None => Vec::new(),
        }
    }

    /// The owner said something at `now`; `new_link` gives a new random link ID.
    pub fn from_owner(
        &mut self,
        message: FromOwner,
        now: u64,
        mut new_link: impl FnMut() -> LinkId,
    ) -> Vec<Effect> {
        match message {
            FromOwner::MakeLink { lasts } => {
                let pruned = self.prune(now);
                let fresh = (0..8)
                    .map(|_| new_link())
                    .find(|id| self.stored.links.iter().all(|link| link.id != *id));
                match fresh {
                    Some(id) if self.stored.links.len() < LINKS_MOST => {
                        let link = Link {
                            id,
                            expires: lasts.map(|seconds| now.saturating_add(seconds)),
                        };
                        self.stored.links.push(link);
                        let mut effects = self.changed();
                        effects.push(Effect::ToOwner(ToOwner::LinkMade { link }));
                        effects
                    }
                    _ => {
                        let mut effects = if pruned { self.changed() } else { Vec::new() };
                        effects.push(Effect::ToOwner(ToOwner::TooManyLinks));
                        effects
                    }
                }
            }
            FromOwner::Withdraw { link } => {
                let before = self.stored.links.len();
                self.stored.links.retain(|kept| kept.id != link);
                let withdrawn = self.stored.links.len() != before;
                let mut effects = if withdrawn {
                    self.changed()
                } else {
                    Vec::new()
                };
                effects.push(Effect::ToOwner(ToOwner::Withdrawn { link }));
                effects
            }
            FromOwner::ListLinks => {
                let mut effects = if self.prune(now) {
                    self.changed()
                } else {
                    Vec::new()
                };
                effects.push(Effect::ToOwner(ToOwner::Links {
                    links: self.stored.links.clone(),
                }));
                effects
            }
            FromOwner::Call { call, message } => {
                if self.caller.as_ref().and_then(Caller::call) != Some(call) {
                    return Vec::new();
                }
                let mut effects = Vec::new();
                if matches!(self.caller, Some(Caller::Waking(_))) {
                    self.caller = Some(Caller::InCall(call));
                    effects.push(Effect::CallerIs(Caller::InCall(call)));
                }
                let ends = message.ends();
                effects.push(Effect::ToCaller(ToCaller::Call { call, message }));
                if ends {
                    self.caller = None;
                    effects.extend([Effect::CloseCaller, Effect::EndRelays(call)]);
                }
                effects
            }
            FromOwner::WakeKey => vec![Effect::WakeKey],
            FromOwner::WakeBy { token } => {
                if token == self.stored.wake
                    || token.as_deref().is_some_and(|token| !is_token(token))
                {
                    return Vec::new();
                }
                if token.is_some() && token == self.stored.gone {
                    return vec![Effect::ToOwner(ToOwner::WakeGone)];
                }
                self.stored.wake.clone_from(&token);
                // Tried at once, so that one that never worked is replaced before a ring needs it; an iPhone would ring for it.
                let tried = token
                    .filter(|token| !token.starts_with(APPLE))
                    .map(|token| Effect::Wake(token, None));
                std::iter::once(Effect::Store).chain(tried).collect()
            }
        }
    }

    /// The alarm went off at `now`: expired links go, and the alarm is set for the next.
    pub fn alarm(&mut self, now: u64) -> Vec<Effect> {
        if self.prune(now) {
            self.changed()
        } else {
            vec![Effect::Alarm(self.next_expiry())]
        }
    }

    fn is_open(&self, link: LinkId, now: u64) -> bool {
        self.stored
            .links
            .iter()
            .any(|kept| kept.id == link && kept.expires.is_none_or(|expires| expires > now))
    }

    fn prune(&mut self, now: u64) -> bool {
        let before = self.stored.links.len();
        self.stored
            .links
            .retain(|kept| kept.expires.is_none_or(|expires| expires > now));
        self.stored.links.len() != before
    }

    fn next_expiry(&self) -> Option<u64> {
        self.stored
            .links
            .iter()
            .filter_map(|link| link.expires)
            .min()
    }

    fn changed(&self) -> Vec<Effect> {
        vec![Effect::Store, Effect::Alarm(self.next_expiry())]
    }
}

/// Whether `token` can stand in a push service's address as it is.
fn is_token(token: &str) -> bool {
    (1..=TOKEN_MOST).contains(&token.len())
        && token
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_:".contains(&byte))
}

#[cfg(test)]
mod tests;
