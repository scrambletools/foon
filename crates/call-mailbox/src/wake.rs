//! What wakes a phone's app for a ring. For Android it's an empty Web Push (RFC 8030) signed with the service's own key (RFC 8292), so the push service hears neither who calls nor by which link. For an iPhone it's a push to Apple's service, signed with the key Apple gave foon's maker, that holds only the call's random number, which the phone must show a call for at once.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::pkcs8::DecodePrivateKey;

use crate::id::CallId;
use crate::mailbox::APPLE;

/// Google's push service, which Android phones listen to.
pub const WAKE_SERVICE: &str = "https://fcm.googleapis.com";

/// Who sends, for the push service to turn to.
const SENDER: &str = "https://foon.run";

/// How long the push service tries to reach the phone, in seconds: as long as a caller waits.
const TRIED_FOR: u32 = 45;

/// How long a signature holds, in seconds.
const SIGNED_FOR: u64 = 3_600;

/// Apple's push service, and what the pushes that ring foon's iPhone app go by there.
const APPLE_SERVICE: &str = "https://api.push.apple.com";
const APPLE_TOPIC: &str = "run.foon.voip";

/// How long one signature serves for Apple, in seconds, which refuses new ones more often than every 20 minutes and any older than an hour.
const APPLE_SIGNED_FOR: u64 = 1_800;

/// The key a service wakes phones with, which their tokens are bound to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WakeKey(SigningKey);

/// The key Apple gave foon's maker to send pushes with, its ID, and the maker's team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppleKey {
    key: SigningKey,
    id: String,
    team: String,
}

/// A POST that wakes a phone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Knock {
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: String,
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
        let signed = signed(
            &self.0,
            r#"{"typ":"JWT","alg":"ES256"}"#,
            &format!(
                r#"{{"aud":"{WAKE_SERVICE}","exp":{},"sub":"{SENDER}"}}"#,
                now + SIGNED_FOR
            ),
        );
        Knock {
            url: format!("{WAKE_SERVICE}/fcm/send/{token}"),
            headers: vec![
                (
                    "Authorization",
                    format!("vapid t={signed}, k={}", self.public()),
                ),
                ("TTL", TRIED_FOR.to_string()),
                ("Urgency", "high".into()),
            ],
            body: String::new(),
        }
    }
}

impl AppleKey {
    /// The key from the text of Apple's .p8 file.
    pub fn parse(text: &str, id: &str, team: &str) -> Option<AppleKey> {
        let base64: String = text
            .lines()
            .filter(|line| !line.starts_with("-----"))
            .flat_map(|line| line.chars().filter(|character| !character.is_whitespace()))
            .collect();
        let plain = |text: &str| text.trim().to_owned();
        let named =
            |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_alphanumeric());
        let (id, team) = (plain(id), plain(team));
        Some(AppleKey {
            key: SigningKey::from_pkcs8_der(&STANDARD.decode(base64).ok()?).ok()?,
            id: Some(id).filter(|id| named(id))?,
            team: Some(team).filter(|team| named(team))?,
        })
    }

    /// What rings the iPhone `token` names for `call`, at `now` in seconds since 1970, or none for a token that isn't an iPhone's.
    pub fn knock(&self, token: &str, call: CallId, now: u64) -> Option<Knock> {
        let device = token.strip_prefix(APPLE)?;
        if device.is_empty() || !device.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        // The same for a while, as the signature is always the same for the same claims.
        let since = now - now % APPLE_SIGNED_FOR;
        let signed = signed(
            &self.key,
            &format!(r#"{{"alg":"ES256","kid":"{}"}}"#, self.id),
            &format!(r#"{{"iss":"{}","iat":{since}}}"#, self.team),
        );
        Some(Knock {
            url: format!("{APPLE_SERVICE}/3/device/{device}"),
            headers: vec![
                ("authorization", format!("bearer {signed}")),
                ("apns-topic", APPLE_TOPIC.into()),
                ("apns-push-type", "voip".into()),
                ("apns-priority", "10".into()),
                ("apns-expiration", (now + u64::from(TRIED_FOR)).to_string()),
            ],
            body: format!(r#"{{"aps":{{}},"call":"{call}"}}"#),
        })
    }
}

/// A JSON Web Token of `header` and `claims`, signed with `key`.
fn signed(key: &SigningKey, header: &str, claims: &str) -> String {
    let (header, claims) = (
        URL_SAFE_NO_PAD.encode(header),
        URL_SAFE_NO_PAD.encode(claims),
    );
    let signature: Signature = key.sign(format!("{header}.{claims}").as_bytes());
    let signature = URL_SAFE_NO_PAD.encode(signature.to_bytes());
    format!("{header}.{claims}.{signature}")
}

/// Whether the push service's answer says that the token is no more.
pub fn is_gone(status: u16) -> bool {
    matches!(status, 404 | 410)
}

/// Whether Apple's answer says that the token is no more, or never was one for foon.
pub fn is_gone_at_apple(status: u16, answer: &str) -> bool {
    status == 410
        || status == 400
            && ["BadDeviceToken", "DeviceTokenNotForTopic"]
                .iter()
                .any(|reason| answer.contains(reason))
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

    /// A key as Apple's .p8 files hold them.
    fn p8() -> String {
        // PKCS #8 for P-256, up to the key itself.
        let mut der = b"\x30\x41\x02\x01\x00\x30\x13\x06\x07\x2a\x86\x48\xce\x3d\x02\x01\x06\x08\x2a\x86\x48\xce\x3d\x03\x01\x07\x04\x27\x30\x25\x02\x01\x01\x04\x20".to_vec();
        der.extend(key().0.to_bytes());
        format!(
            "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
            STANDARD.encode(der)
        )
    }

    #[test]
    fn a_ring_for_an_iphone_is_signed_for_apple_and_names_only_the_call() {
        let key = AppleKey::parse(&p8(), "ABC123DEFG\n", "TEAM123456").unwrap();
        let knock = key.knock("apple:00ff", CallId(7), NOW + 100).unwrap();
        assert_eq!(knock.url, "https://api.push.apple.com/3/device/00ff");
        assert_eq!(knock.body, r#"{"aps":{},"call":"0000000000000007"}"#);
        let (signed, signature) = knock.headers[0]
            .1
            .strip_prefix("bearer ")
            .and_then(|token| token.rsplit_once('.'))
            .unwrap();
        let signature = URL_SAFE_NO_PAD.decode(signature).unwrap();
        key.key
            .verifying_key()
            .verify(
                signed.as_bytes(),
                &Signature::from_slice(&signature).unwrap(),
            )
            .unwrap();
        let (header, claims) = signed.split_once('.').unwrap();
        let text = |part| String::from_utf8(URL_SAFE_NO_PAD.decode(part).unwrap()).unwrap();
        assert_eq!(text(header), r#"{"alg":"ES256","kid":"ABC123DEFG"}"#);
        assert_eq!(text(claims), r#"{"iss":"TEAM123456","iat":1800000000}"#);
        let later = key.knock("apple:00ff", CallId(8), NOW + 1_000).unwrap();
        assert_eq!(later.headers[0], knock.headers[0]);
    }

    #[test]
    fn only_an_iphones_token_goes_to_apple() {
        let key = AppleKey::parse(&p8(), "ABC123DEFG", "TEAM123456").unwrap();
        for token in ["00ff", "apple:", "apple:../x"] {
            assert_eq!(key.knock(token, CallId(7), NOW), None, "{token}");
        }
        assert!(AppleKey::parse(&p8(), "", "TEAM123456").is_none());
        assert!(AppleKey::parse("no key", "ABC123DEFG", "TEAM123456").is_none());
    }

    #[test]
    fn apple_says_which_tokens_are_gone() {
        assert!(is_gone_at_apple(410, ""));
        assert!(is_gone_at_apple(400, r#"{"reason":"BadDeviceToken"}"#));
        assert!(!is_gone_at_apple(400, r#"{"reason":"BadTopic"}"#));
        assert!(!is_gone_at_apple(403, ""));
    }
}
