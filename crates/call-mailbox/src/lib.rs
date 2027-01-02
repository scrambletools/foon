//! Call links, and the mailbox that rings foon over the internet.
//!
//! Each person who makes call links has a mailbox on foon's service. It
//! keeps their links and passes a call's messages between the two apps
//! from the ring until the call ends; the call's sound and pictures never
//! go through it. A link's secret, after its `#`, never reaches the
//! service: the caller proves with it that it holds the link, and the
//! maker's app checks the proof.
//!
//! This crate is what the service and the app share: the links and the
//! service's paths, the IDs and keys, the messages, and the mailbox's
//! logic ([`Mailbox`]), which does no I/O, so the service runs it on
//! Cloudflare's Workers and tests run it anywhere.

mod id;
mod link;
mod mailbox;
mod message;
#[cfg(feature = "wake")]
mod wake;

pub use id::{BadId, CallId, Key, KeyHash, LinkId, MailboxId, Secret};
pub use link::{CallLink, LINK_START, Route, owner_path};
pub use mailbox::{APPLE, Caller, Effect, LINKS_MOST, Mailbox, Ring, Stored};
pub use message::{
    CallMessage, FromCaller, FromOwner, Link, MESSAGE_MOST, NAME_MOST, PING, PONG, PROOF_MOST,
    Refusal, Relay, TOKEN_MOST, ToCaller, ToOwner, from_text, to_text,
};
#[cfg(feature = "wake")]
pub use wake::{AppleKey, Knock, WAKE_SERVICE, WakeKey, is_gone, is_gone_at_apple};
