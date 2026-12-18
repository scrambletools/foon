//! A mailbox's logic without I/O: its host feeds it what happens on its connections and does what it answers.

use serde::{Deserialize, Serialize};

use crate::id::{CallId, Key, KeyHash, LinkId};
use crate::message::{
    FromCaller, FromOwner, Link, NAME_MOST, PROOF_MOST, Refusal, ToCaller, ToOwner,
};

/// The most links a mailbox holds at once.
pub const LINKS_MOST: usize = 100;

/// What a mailbox keeps between connections, as its host stores it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stored {
    pub key: KeyHash,
    pub links: Vec<Link>,
}

/// How the caller's connection stands, which its host keeps with the connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Caller {
    /// Connected through a link, and not yet rung.
    Knocked(LinkId),
    /// Rung: the call is under way.
    InCall(CallId),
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

    pub fn caller(&self) -> Option<Caller> {
        self.caller
    }

    /// Whether `key` opens the mailbox to its owner.
    pub fn opens_for(&self, key: &Key) -> bool {
        key.hash() == self.stored.key
    }

    /// The owner's app connected, in place of any connection it had before.
    pub fn owner_came(&mut self) {
        self.owner = true;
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
        if !self.owner {
            return Err(Refusal::Away);
        }
        let caller = Caller::Knocked(link);
        self.caller = Some(caller);
        Ok(vec![Effect::CallerIs(caller)])
    }

    /// The caller said something.
    pub fn from_caller(&mut self, message: FromCaller) -> Vec<Effect> {
        match (self.caller, message) {
            (
                Some(Caller::Knocked(link)),
                FromCaller::Ring {
                    call,
                    name,
                    proof,
                    preview,
                },
            ) => {
                if name.len() > NAME_MOST || proof.len() > PROOF_MOST {
                    self.caller = None;
                    return vec![Effect::CloseCaller];
                }
                if !self.owner {
                    self.caller = None;
                    return vec![
                        Effect::ToCaller(ToCaller::Refused { why: Refusal::Away }),
                        Effect::CloseCaller,
                    ];
                }
                let caller = Caller::InCall(call);
                self.caller = Some(caller);
                vec![
                    Effect::CallerIs(caller),
                    Effect::Relays(call),
                    Effect::ToOwner(ToOwner::Rung {
                        call,
                        link,
                        name,
                        proof,
                        preview,
                    }),
                ]
            }
            (Some(Caller::InCall(current)), FromCaller::Call { call, message })
                if call == current =>
            {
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

    /// The caller's connection closed.
    pub fn caller_left(&mut self) -> Vec<Effect> {
        match self.caller.take() {
            Some(Caller::InCall(call)) => vec![
                Effect::ToOwner(ToOwner::CallerLeft { call }),
                Effect::EndRelays(call),
            ],
            _ => Vec::new(),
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
            FromOwner::Call { call, message } => match self.caller {
                Some(Caller::InCall(current)) if current == call => {
                    let ends = message.ends();
                    let mut effects = vec![Effect::ToCaller(ToCaller::Call { call, message })];
                    if ends {
                        self.caller = None;
                        effects.extend([Effect::CloseCaller, Effect::EndRelays(call)]);
                    }
                    effects
                }
                _ => Vec::new(),
            },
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

#[cfg(test)]
mod tests;
