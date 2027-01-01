//! The messages on a mailbox's WebSockets, as JSON text.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::id::{CallId, LinkId};

/// The most bytes of a message's text; the service drops longer ones unread.
pub const MESSAGE_MOST: usize = 16 * 1024;

/// The most bytes of a caller's name, in UTF-8, as on AVB.
pub const NAME_MOST: usize = 64;

/// The most bytes of a ring's proof.
pub const PROOF_MOST: usize = 128;

/// The most bytes of the token a phone's app is woken by.
pub const TOKEN_MOST: usize = 512;

/// What an owner's app sends now and then to keep its connection, answered with [`PONG`] without waking the mailbox.
pub const PING: &str = "ping";

pub const PONG: &str = "pong";

/// What a call's two sides tell each other through the mailbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CallMessage {
    /// The maker's app rings, as its name, with a proof that it holds the link's secret.
    Ringing {
        name: String,
        proof: String,
    },
    Accept,
    Decline,
    /// The maker is in another call.
    Busy,
    /// The caller gives up, or either side has no such call.
    Cancel,
    HangUp,
    /// Said every 2 seconds by each side while the call rings and lasts.
    Alive,
    /// The caller's session description for the call's sound and picture, sent once the maker's app rings, with a proof made with the link's secret.
    Offer {
        sdp: String,
        proof: String,
    },
    /// The maker's session description, answering the offer once the call is accepted, or once the caller lets a preview run, with its proof.
    Answer {
        sdp: String,
        proof: String,
    },
    /// The maker's app asks to see and hear the caller while it rings, for a ring that let it.
    Preview,
    /// The caller lets the preview run: its sound and pictures go once the maker answers the offer, and the maker's go only once it accepts.
    Previewing,
    /// The caller doesn't let a preview run, or no longer does.
    NoPreview,
}

impl CallMessage {
    /// Whether the call is over once this is said.
    pub fn ends(&self) -> bool {
        matches!(
            self,
            CallMessage::Decline | CallMessage::Busy | CallMessage::Cancel | CallMessage::HangUp
        )
    }
}

/// A TURN server a call's two sides may relay through where they can't reach each other directly, as WebRTC's iceServers name one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Relay {
    /// As `turn:host:port?transport=udp`.
    pub urls: Vec<String>,
    pub username: String,
    pub credential: String,
}

/// A link, and when it expires in seconds since 1970, if it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub id: LinkId,
    pub expires: Option<u64>,
}

/// From an app to its own mailbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum FromOwner {
    /// A new link lasting that many seconds, or until withdrawn.
    MakeLink {
        lasts: Option<u64>,
    },
    Withdraw {
        link: LinkId,
    },
    ListLinks,
    Call {
        call: CallId,
        message: CallMessage,
    },
    /// Asks for the key a phone's app gets a token with, to be woken by for a ring.
    WakeKey,
    /// The token to wake the phone's app by when its links ring, or none to leave it asleep.
    WakeBy {
        token: Option<String>,
    },
}

/// From a mailbox to its owner's app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ToOwner {
    LinkMade {
        link: Link,
    },
    /// The link is gone, or was never there.
    Withdrawn {
        link: LinkId,
    },
    Links {
        links: Vec<Link>,
    },
    /// The mailbox holds as many links as it may.
    TooManyLinks,
    /// Someone opened a link; the proof shows whether they hold its secret.
    Rung {
        call: CallId,
        link: LinkId,
        name: String,
        proof: String,
        /// The caller lets this side see and hear it while it rings, if asked.
        #[serde(default, skip_serializing_if = "is_false")]
        preview: bool,
    },
    Call {
        call: CallId,
        message: CallMessage,
    },
    /// The caller's connection closed during the call.
    CallerLeft {
        call: CallId,
    },
    /// The relays this side may use for the call that rings, before it's told it rings; none where the service has none.
    Relays {
        call: CallId,
        relays: Vec<Relay>,
    },
    /// The key asked for, or none where the service wakes nobody.
    WakeKey {
        key: Option<String>,
        /// The service wakes iPhones too, by the token Apple gives their app.
        #[serde(default, skip_serializing_if = "is_false")]
        apple: bool,
    },
    /// The token left is no more: the phone's app is to get another.
    WakeGone,
}

/// From an app that opened a link to the mailbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum FromCaller {
    Ring {
        call: CallId,
        name: String,
        proof: String,
        /// The caller lets the maker's app see and hear it while it rings, if asked.
        #[serde(default, skip_serializing_if = "is_false")]
        preview: bool,
    },
    Call {
        call: CallId,
        message: CallMessage,
    },
}

/// From a mailbox to an app that opened one of its links.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ToCaller {
    /// Sent before the mailbox closes the connection.
    Refused {
        why: Refusal,
    },
    Call {
        call: CallId,
        message: CallMessage,
    },
    /// The maker's connection closed during the call; it may come back.
    OwnerLeft {
        call: CallId,
    },
    /// The relays this side may use for its call, before the maker's app answers the ring.
    Relays {
        call: CallId,
        relays: Vec<Relay>,
    },
    /// The maker's phone is being woken for the call, which takes longer than a ring usually does.
    Waking {
        call: CallId,
    },
}

/// Why a mailbox will not ring its maker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Refusal {
    /// The link expired, was withdrawn, or never was.
    Closed,
    /// The mailbox carries another call.
    Busy,
    /// The maker's app is not connected.
    Away,
}

/// Leaves a flag that is off out of a message, so one without it reads as before.
fn is_false(flag: &bool) -> bool {
    !flag
}

/// A message as the text a WebSocket carries.
pub fn to_text<T: Serialize>(message: &T) -> String {
    serde_json::to_string(message).expect("call messages always serialize")
}

/// A message from a WebSocket's text, or `None` if it is too long or not one.
pub fn from_text<T: DeserializeOwned>(text: &str) -> Option<T> {
    if text.len() > MESSAGE_MOST {
        return None;
    }
    serde_json::from_str(text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_read_as_json() {
        assert_eq!(
            to_text(&FromOwner::MakeLink {
                lasts: Some(86_400)
            }),
            r#"{"type":"make-link","lasts":86400}"#
        );
        assert_eq!(
            to_text(&FromCaller::Call {
                call: CallId(0xff),
                message: CallMessage::HangUp
            }),
            r#"{"type":"call","call":"00000000000000ff","message":"hang-up"}"#
        );
        assert_eq!(
            to_text(&ToCaller::Refused { why: Refusal::Away }),
            r#"{"type":"refused","why":"away"}"#
        );
        assert_eq!(
            to_text(&ToCaller::Relays {
                call: CallId(1),
                relays: vec![Relay {
                    urls: vec!["turn:turn.example:3478?transport=udp".into()],
                    username: "u".into(),
                    credential: "c".into(),
                }]
            }),
            r#"{"type":"relays","call":"0000000000000001","relays":[{"urls":["turn:turn.example:3478?transport=udp"],"username":"u","credential":"c"}]}"#
        );
    }

    #[test]
    fn messages_go_round() {
        let rung = ToOwner::Rung {
            call: CallId(1),
            link: LinkId([4; 10]),
            name: "Desk".into(),
            proof: "proof".into(),
            preview: true,
        };
        assert_eq!(from_text::<ToOwner>(&to_text(&rung)), Some(rung));
        let asked = FromOwner::Call {
            call: CallId(1),
            message: CallMessage::Preview,
        };
        assert_eq!(from_text::<FromOwner>(&to_text(&asked)), Some(asked));
        let links = ToOwner::Links {
            links: vec![Link {
                id: LinkId([5; 10]),
                expires: None,
            }],
        };
        assert_eq!(from_text::<ToOwner>(&to_text(&links)), Some(links));
        let offer = FromCaller::Call {
            call: CallId(2),
            message: CallMessage::Offer {
                sdp: "v=0\r\no=- 1 2 IN IP4 0.0.0.0\r\n".into(),
                proof: "proof".into(),
            },
        };
        assert_eq!(from_text::<FromCaller>(&to_text(&offer)), Some(offer));
    }

    #[test]
    fn long_or_strange_text_is_dropped() {
        let long = format!(
            r#"{{"type":"ring","call":"0000000000000001","name":"{}","proof":""}}"#,
            "x".repeat(MESSAGE_MOST)
        );
        assert_eq!(from_text::<FromCaller>(&long), None);
        assert_eq!(from_text::<FromCaller>(r#"{"type":"shout"}"#), None);
        assert_eq!(from_text::<FromCaller>("not json"), None);
    }

    #[test]
    fn which_messages_end_a_call() {
        assert!(CallMessage::HangUp.ends());
        assert!(CallMessage::Decline.ends());
        assert!(!CallMessage::Accept.ends());
        assert!(!CallMessage::Alive.ends());
        assert!(
            !CallMessage::Answer {
                sdp: String::new(),
                proof: String::new()
            }
            .ends()
        );
        assert!(
            !CallMessage::Ringing {
                name: String::new(),
                proof: String::new()
            }
            .ends()
        );
    }

    #[test]
    fn a_ring_says_it_lets_a_preview_only_when_it_does() {
        let ring = |preview| FromCaller::Ring {
            call: CallId(3),
            name: "Desk".into(),
            proof: "p".into(),
            preview,
        };
        // A ring without a preview reads as it did before there were any.
        let plain = r#"{"type":"ring","call":"0000000000000003","name":"Desk","proof":"p"}"#;
        assert_eq!(to_text(&ring(false)), plain);
        assert_eq!(from_text::<FromCaller>(plain), Some(ring(false)));
        assert_eq!(
            to_text(&ring(true)),
            r#"{"type":"ring","call":"0000000000000003","name":"Desk","proof":"p","preview":true}"#
        );
        assert_eq!(
            to_text(&ToCaller::Call {
                call: CallId(3),
                message: CallMessage::NoPreview
            }),
            r#"{"type":"call","call":"0000000000000003","message":"no-preview"}"#
        );
        assert!(!CallMessage::Preview.ends());
        assert!(!CallMessage::Previewing.ends());
        assert!(!CallMessage::NoPreview.ends());
    }

    #[test]
    fn ringing_reads_as_json() {
        let ringing = FromOwner::Call {
            call: CallId(2),
            message: CallMessage::Ringing {
                name: "Mac mini".into(),
                proof: "p".into(),
            },
        };
        assert_eq!(
            to_text(&ringing),
            r#"{"type":"call","call":"0000000000000002","message":{"ringing":{"name":"Mac mini","proof":"p"}}}"#
        );
        assert_eq!(from_text::<FromOwner>(&to_text(&ringing)), Some(ringing));
    }
}
