//! The mailboxes that have connections, and what their connections tell them.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Mutex, MutexGuard, PoisonError};

use call_mailbox::{
    APPLE, Effect, FromCaller, FromOwner, Key, LinkId, Mailbox, MailboxId, Refusal, Route,
    ToCaller, ToOwner, from_text, to_text,
};
use tokio::sync::mpsc::UnboundedSender;

use crate::storage::Storage;

/// What a connection is told to do from elsewhere.
pub(crate) enum Say {
    Text(String),
    Close,
}

/// How a connection is told what to do.
pub(crate) type Line = UnboundedSender<Say>;

/// A phone to wake for a ring in its mailbox, by its token.
pub(crate) type Wake = (MailboxId, String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    Owner,
    Caller,
}

/// Why a connection was not let in.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Turned {
    /// A caller, told why before its connection closes.
    Refused(Refusal),
    /// An owner without its mailbox's key, or a mailbox that could not be read.
    Shut,
}

/// Whether a connection goes on after what it said.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Heard {
    Kept,
    /// Ends the connection without a goodbye, for tests.
    Cut,
}

/// A mailbox, and its owner's and its caller's connections, each by its number.
struct Host {
    mailbox: Mailbox,
    owner: Option<(u64, Line)>,
    caller: Option<(u64, Line)>,
}

pub(crate) struct Hosts {
    hosted: Mutex<HashMap<MailboxId, Host>>,
    storage: Storage,
    relays: Vec<call_mailbox::Relay>,
    /// The key phones get their tokens with, and where those to wake go.
    wake_key: Option<String>,
    wakes: UnboundedSender<Wake>,
    /// Cuts the owner's line once its mailbox has made the next link, before the owner hears of it.
    #[cfg(feature = "testing")]
    pub(crate) cut_after_link: std::sync::atomic::AtomicBool,
}

impl Hosts {
    pub(crate) fn new(
        storage: Storage,
        relays: Vec<call_mailbox::Relay>,
        wake_key: Option<String>,
        wakes: UnboundedSender<Wake>,
    ) -> Hosts {
        Hosts {
            hosted: Mutex::default(),
            storage,
            relays,
            wake_key,
            wakes,
            #[cfg(feature = "testing")]
            cut_after_link: std::sync::atomic::AtomicBool::new(false),
        }
    }

    fn hosted(&self) -> MutexGuard<'_, HashMap<MailboxId, Host>> {
        self.hosted.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether `key` may open `mailbox` as its owner: nobody has claimed it yet, or the key is its own.
    pub(crate) fn owner_may_enter(&self, mailbox: MailboxId, key: &Key) -> bool {
        if let Some(host) = self.hosted().get(&mailbox) {
            return host.mailbox.opens_for(key);
        }
        match self.storage.load(mailbox) {
            Ok(Some(stored)) => Mailbox::restore(stored, false, None).opens_for(key),
            Ok(None) => true,
            Err(_) => false,
        }
    }

    /// Lets a connection in by its route: an owner with its key, claiming the mailbox if nobody has, or a caller through a link.
    pub(crate) fn enter(
        &self,
        route: Route,
        key: Option<Key>,
        number: u64,
        line: Line,
    ) -> Result<(MailboxId, Role), Turned> {
        let mailbox = route.mailbox();
        let mut hosted = self.hosted();
        let host = match hosted.entry(mailbox) {
            Entry::Occupied(occupied) => occupied.into_mut(),
            Entry::Vacant(vacant) => {
                let restored = match (self.storage.load(mailbox), &route, key) {
                    (Ok(Some(stored)), _, _) => Mailbox::restore(stored, false, None),
                    (Ok(None), Route::Owner(_), Some(key)) => {
                        let claimed = Mailbox::new(&key);
                        if let Err(error) = self.storage.save(mailbox, claimed.stored()) {
                            eprintln!("foon-mailbox: could not keep a new mailbox: {error}");
                            return Err(Turned::Shut);
                        }
                        claimed
                    }
                    (Ok(None), Route::Caller(..), _) => {
                        return Err(Turned::Refused(Refusal::Closed));
                    }
                    (Ok(None), Route::Owner(_), None) => return Err(Turned::Shut),
                    (Err(error), _, _) => {
                        eprintln!("foon-mailbox: could not read a mailbox: {error}");
                        return Err(match route {
                            Route::Owner(_) => Turned::Shut,
                            Route::Caller(..) => Turned::Refused(Refusal::Closed),
                        });
                    }
                };
                vacant.insert(Host {
                    mailbox: restored,
                    owner: None,
                    caller: None,
                })
            }
        };
        let entered = match route {
            Route::Owner(_) => match key {
                Some(key) if host.mailbox.opens_for(&key) => {
                    if let Some((_, earlier)) = host.owner.replace((number, line)) {
                        let _ = earlier.send(Say::Close);
                    }
                    let effects = host.mailbox.owner_came();
                    self.apply(mailbox, host, effects);
                    Ok((mailbox, Role::Owner))
                }
                _ => Err(Turned::Shut),
            },
            Route::Caller(_, link) => self.knock(mailbox, host, link, number, line),
        };
        if entered.is_err() {
            forget_if_idle(&mut hosted, mailbox);
        }
        entered
    }

    fn knock(
        &self,
        mailbox: MailboxId,
        host: &mut Host,
        link: LinkId,
        number: u64,
        line: Line,
    ) -> Result<(MailboxId, Role), Turned> {
        let effects = host
            .mailbox
            .knock(link, unix_now())
            .map_err(Turned::Refused)?;
        host.caller = Some((number, line));
        self.apply(mailbox, host, effects);
        Ok((mailbox, Role::Caller))
    }

    /// What connection `number` said, as `role` in `mailbox`; anything from a connection that has been replaced is ignored.
    pub(crate) fn hear(&self, mailbox: MailboxId, role: Role, number: u64, text: &str) -> Heard {
        let mut hosted = self.hosted();
        let Some(host) = hosted.get_mut(&mailbox) else {
            return Heard::Kept;
        };
        if !is_current(host, role, number) {
            return Heard::Kept;
        }
        let (effects, heard) = match role {
            Role::Owner => match from_text::<FromOwner>(text) {
                Some(message) => {
                    let heard = if self.cuts(&message) {
                        Heard::Cut
                    } else {
                        Heard::Kept
                    };
                    let effects = host.mailbox.from_owner(message, unix_now(), new_link);
                    (effects, heard)
                }
                None => return Heard::Kept,
            },
            Role::Caller => match from_text::<FromCaller>(text) {
                Some(message) => (host.mailbox.from_caller(message), Heard::Kept),
                None => return Heard::Kept,
            },
        };
        let effects = if heard == Heard::Cut {
            effects
                .into_iter()
                .filter(|effect| !matches!(effect, Effect::ToOwner(_)))
                .collect()
        } else {
            effects
        };
        self.apply(mailbox, host, effects);
        heard
    }

    /// Whether a test asked to cut the owner's line at this message.
    #[cfg(feature = "testing")]
    fn cuts(&self, message: &FromOwner) -> bool {
        matches!(message, FromOwner::MakeLink { .. })
            && self
                .cut_after_link
                .swap(false, std::sync::atomic::Ordering::Relaxed)
    }

    #[cfg(not(feature = "testing"))]
    fn cuts(&self, _message: &FromOwner) -> bool {
        false
    }

    /// Connection `number` closed; the mailbox hears it only if that connection was still the owner's or the caller's.
    pub(crate) fn leave(&self, mailbox: MailboxId, role: Role, number: u64) {
        let mut hosted = self.hosted();
        let Some(host) = hosted.get_mut(&mailbox) else {
            return;
        };
        if is_current(host, role, number) {
            let effects = match role {
                Role::Owner => {
                    host.owner = None;
                    host.mailbox.owner_left()
                }
                Role::Caller => {
                    host.caller = None;
                    host.mailbox.caller_left()
                }
            };
            self.apply(mailbox, host, effects);
        }
        forget_if_idle(&mut hosted, mailbox);
    }

    /// The push service no longer knows the token `mailbox` was woken by.
    pub(crate) fn cannot_wake(&self, mailbox: MailboxId, token: &str) {
        if let Some(host) = self.hosted().get_mut(&mailbox) {
            let effects = host.mailbox.cannot_wake(token);
            self.apply(mailbox, host, effects);
        }
    }

    /// Lets expired links go from every mailbox kept, as of `now`.
    pub(crate) fn sweep(&self, now: u64) {
        let mailboxes = match self.storage.mailboxes() {
            Ok(mailboxes) => mailboxes,
            Err(error) => {
                eprintln!("foon-mailbox: could not list the mailboxes: {error}");
                return;
            }
        };
        for mailbox in mailboxes {
            let mut hosted = self.hosted();
            if let Some(host) = hosted.get_mut(&mailbox) {
                let effects = host.mailbox.alarm(now);
                self.apply(mailbox, host, effects);
                continue;
            }
            // Still under the lock, so a connection can't load the mailbox while it is swept.
            let Ok(Some(stored)) = self.storage.load(mailbox) else {
                continue;
            };
            let mut kept = Mailbox::restore(stored, false, None);
            if kept.alarm(now).contains(&Effect::Store)
                && let Err(error) = self.storage.save(mailbox, kept.stored())
            {
                eprintln!("foon-mailbox: could not keep a swept mailbox: {error}");
            }
        }
    }

    /// How many links `mailbox` holds.
    pub(crate) fn links_held(&self, mailbox: MailboxId) -> usize {
        if let Some(host) = self.hosted().get(&mailbox) {
            return host.mailbox.stored().links.len();
        }
        self.storage
            .load(mailbox)
            .ok()
            .flatten()
            .map_or(0, |stored| stored.links.len())
    }

    /// Does what the mailbox answered, in order.
    fn apply(&self, mailbox: MailboxId, host: &mut Host, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::ToOwner(message) => {
                    if let Some((_, owner)) = &host.owner {
                        let _ = owner.send(Say::Text(to_text(&message)));
                    }
                }
                Effect::ToCaller(message) => {
                    if let Some((_, caller)) = &host.caller {
                        let _ = caller.send(Say::Text(to_text(&message)));
                    }
                }
                Effect::CloseCaller => {
                    if let Some((_, caller)) = host.caller.take() {
                        let _ = caller.send(Say::Close);
                    }
                }
                Effect::Store => {
                    if let Err(error) = self.storage.save(mailbox, host.mailbox.stored()) {
                        eprintln!("foon-mailbox: could not keep a mailbox: {error}");
                    }
                }
                Effect::Relays(call) => {
                    let relays = self.relays.clone();
                    if let Some((_, owner)) = &host.owner {
                        let message = ToOwner::Relays {
                            call,
                            relays: relays.clone(),
                        };
                        let _ = owner.send(Say::Text(to_text(&message)));
                    }
                    if let Some((_, caller)) = &host.caller {
                        let message = ToCaller::Relays { call, relays };
                        let _ = caller.send(Say::Text(to_text(&message)));
                    }
                }
                Effect::WakeKey => {
                    if let Some((_, owner)) = &host.owner {
                        let key = self.wake_key.clone();
                        let _ =
                            owner.send(Say::Text(to_text(&ToOwner::WakeKey { key, apple: false })));
                    }
                }
                Effect::Wake(token, _) if token.starts_with(APPLE) => {
                    eprintln!(
                        "foon-mailbox: an iPhone stays asleep, as only foon's own service wakes those"
                    );
                }
                Effect::Wake(token, _) => {
                    let _ = self.wakes.send((mailbox, token));
                }
                // The sweep lets links go, connections carry their own state here, and the relays given are the same for every call.
                Effect::Alarm(_) | Effect::CallerIs(_) | Effect::EndRelays(_) => {}
            }
        }
    }
}

fn is_current(host: &Host, role: Role, number: u64) -> bool {
    let current = match role {
        Role::Owner => &host.owner,
        Role::Caller => &host.caller,
    };
    current
        .as_ref()
        .is_some_and(|(current, _)| *current == number)
}

/// Lets a mailbox nobody is connected to go from memory; it is kept in storage.
fn forget_if_idle(hosted: &mut HashMap<MailboxId, Host>, mailbox: MailboxId) {
    if hosted
        .get(&mailbox)
        .is_some_and(|host| host.owner.is_none() && host.caller.is_none())
    {
        hosted.remove(&mailbox);
    }
}

pub(crate) fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_secs())
        .unwrap_or(0)
}

fn new_link() -> LinkId {
    let mut bytes = [0; LinkId::BYTES];
    getrandom::fill(&mut bytes).expect("the system gives random numbers");
    LinkId(bytes)
}

#[cfg(test)]
mod tests;
