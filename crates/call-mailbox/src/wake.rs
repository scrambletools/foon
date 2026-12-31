//! What wakes a phone's app for a ring: an empty Web Push (RFC 8030) signed with the service's own key (RFC 8292), so the push service hears neither who calls nor by which link.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};

/// Google's push service, which Android phones listen to.
pub const WAKE_SERVICE: &str = "https://fcm.googleapis.com";

/// Who sends, for the push service to turn to.
const SENDER: &str = "https://foon.run";

/// How long the push service tries to reach the phone, in seconds: as long as a caller waits.
const TRIED_FOR: u32 = 45;

/// How long a signature holds, in seconds.
const SIGNED_FOR: u64 = 3_600;

/// The key a service wakes phones with, which their tokens are bound to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WakeKey(SigningKey);

/// A POST without a body that wakes a phone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Knock {
    pub url: String,
    pub headers: [(&'static str, String); 3],
}

impl WakeKey {
    pub const BYTES: usize = 32;

    /// None for the few numbers that are no key.
    pub fn from_bytes(bytes: &[u8]) -> Option<WakeKey> {
        SigningKey::from_slice(bytes).ok().map(WakeKey)
    }

    /// The key as text, in base64url.
    pub fn parse(text: &str) -> Option<WakeKey> {
        WakeKey::from_bytes(&URL_SAFE_NO_PAD.decode(text.trim()).ok()?)
    }

    pub fn to_text(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0.to_bytes())
    }

    /// The half a phone's app gets its token with.
    pub fn public(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0.verifying_key().to_sec1_point(false))
    }

    /// What wakes the phone `token` names, at `now` in seconds since 1970.
    pub fn knock(&self, token: &str, now: u64) -> Knock {
        let header = URL_SAFE_NO_PAD.encode(r#"{"typ":"JWT","alg":"ES256"}"#);
        let claims = URL_SAFE_NO_PAD.encode(format!(
            r#"{{"aud":"{WAKE_SERVICE}","exp":{},"sub":"{SENDER}"}}"#,
            now + SIGNED_FOR
        ));
        let signature: Signature = self.0.sign(format!("{header}.{claims}").as_bytes());
        let signature = URL_SAFE_NO_PAD.encode(signature.to_bytes());
        Knock {
            url: format!("{WAKE_SERVICE}/fcm/send/{token}"),
            headers: [
                (
                    "Authorization",
                    format!("vapid t={header}.{claims}.{signature}, k={}", self.public()),
                ),
                ("TTL", TRIED_FOR.to_string()),
                ("Urgency", "high".into()),
            ],
        }
    }
}

/// Whether the push service's answer says that the token is no more.
pub fn is_gone(status: u16) -> bool {
    matches!(status, 404 | 410)
}

#[cfg(test)]
mod tests {
    use p256::ecdsa::VerifyingKey;
    use p256::ecdsa::signature::Verifier;

    use super::*;

    const NOW: u64 = 1_800_000_000;

    fn key() -> WakeKey {
        WakeKey::from_bytes(&[7; WakeKey::BYTES]).unwrap()
    }

    #[test]
    fn keys_go_round_as_text() {
        assert_eq!(
            WakeKey::parse(&format!("{}\n", key().to_text()))
                .unwrap()
                .public(),
            key().public()
        );
        assert_eq!(key().public().len(), 87);
        assert!(WakeKey::parse("").is_none());
        assert!(WakeKey::from_bytes(&[0; WakeKey::BYTES]).is_none());
    }

    #[test]
    fn a_knock_is_signed_for_the_push_service_and_names_nobody() {
        let knock = key().knock("abc:DEF", NOW);
        assert_eq!(knock.url, "https://fcm.googleapis.com/fcm/send/abc:DEF");
        let said = knock.headers[0].1.strip_prefix("vapid t=").unwrap();
        let (token, public) = said.split_once(", k=").unwrap();
        let (signed, signature) = token.rsplit_once('.').unwrap();
        let public = URL_SAFE_NO_PAD.decode(public).unwrap();
        let signature = URL_SAFE_NO_PAD.decode(signature).unwrap();
        VerifyingKey::from_sec1_bytes(&public)
            .unwrap()
            .verify(
                signed.as_bytes(),
                &Signature::from_slice(&signature).unwrap(),
            )
            .unwrap();
        let claims = URL_SAFE_NO_PAD
            .decode(signed.split_once('.').unwrap().1)
            .unwrap();
        assert_eq!(
            String::from_utf8(claims).unwrap(),
            r#"{"aud":"https://fcm.googleapis.com","exp":1800003600,"sub":"https://foon.run"}"#
        );
    }
}
