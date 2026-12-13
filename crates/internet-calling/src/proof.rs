//! Proofs that a message comes from someone holding a link's secret, which the mailbox service never has.

use aws_lc_rs::hmac;
use call_mailbox::{CallId, Secret};

/// How far, in seconds, a proof's time may be from this computer's clock.
pub(crate) const PROOF_AGE: u64 = 300;

/// What a proof vouches for, so a proof made for one cannot stand for the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Purpose {
    /// The caller's ring.
    Ring,
    /// The maker's answer that it rings.
    Ringing,
    /// The caller's session description, whose keys a mailbox service could otherwise swap for its own.
    Offer,
    /// The maker's session description.
    Answer,
}

impl Purpose {
    fn label(self) -> &'static [u8] {
        match self {
            Purpose::Ring => b"foon ring",
            Purpose::Ringing => b"foon ringing",
            Purpose::Offer => b"foon offer",
            Purpose::Answer => b"foon answer",
        }
    }
}

fn signed(purpose: Purpose, call: CallId, name: &str, at: u64) -> Vec<u8> {
    let label = purpose.label();
    let mut data = Vec::with_capacity(label.len() + 17 + name.len());
    data.extend_from_slice(label);
    data.push(0);
    data.extend_from_slice(&call.0.to_be_bytes());
    data.extend_from_slice(&at.to_be_bytes());
    data.extend_from_slice(name.as_bytes());
    data
}

fn key(secret: &Secret) -> hmac::Key {
    hmac::Key::new(hmac::HMAC_SHA256, &secret.0)
}

/// The proof, made at `at` in seconds since 1970, that the sender of `name` for `call` holds `secret`.
pub(crate) fn make(secret: &Secret, purpose: Purpose, call: CallId, name: &str, at: u64) -> String {
    let tag = hmac::sign(&key(secret), &signed(purpose, call, name, at));
    let hex: String = tag
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{at}.{hex}")
}

/// Whether `proof` shows that whoever sent `name` for `call` holds `secret`, and was made close to `now`.
pub(crate) fn check(
    secret: &Secret,
    purpose: Purpose,
    call: CallId,
    name: &str,
    proof: &str,
    now: u64,
) -> bool {
    let Some((at, hex)) = proof.split_once('.') else {
        return false;
    };
    let Ok(at) = at.parse::<u64>() else {
        return false;
    };
    if at.abs_diff(now) > PROOF_AGE || hex.len() % 2 != 0 || !hex.is_ascii() {
        return false;
    }
    let tag: Option<Vec<u8>> = (0..hex.len())
        .step_by(2)
        .map(|start| u8::from_str_radix(&hex[start..start + 2], 16).ok())
        .collect();
    let Some(tag) = tag else {
        return false;
    };
    hmac::verify(&key(secret), &signed(purpose, call, name, at), &tag).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: Secret = Secret([7; 16]);
    const CALL: CallId = CallId(99);
    const NOW: u64 = 1_800_000_000;

    #[test]
    fn a_proof_checks_with_its_secret() {
        let proof = make(&SECRET, Purpose::Ring, CALL, "Desk", NOW);
        assert!(proof.len() <= call_mailbox::PROOF_MOST);
        assert!(check(&SECRET, Purpose::Ring, CALL, "Desk", &proof, NOW));
        assert!(check(
            &SECRET,
            Purpose::Ring,
            CALL,
            "Desk",
            &proof,
            NOW + PROOF_AGE
        ));
    }

    #[test]
    fn a_proof_fails_for_anything_else() {
        let proof = make(&SECRET, Purpose::Ring, CALL, "Desk", NOW);
        assert!(!check(
            &Secret([8; 16]),
            Purpose::Ring,
            CALL,
            "Desk",
            &proof,
            NOW
        ));
        assert!(!check(&SECRET, Purpose::Ringing, CALL, "Desk", &proof, NOW));
        assert!(!check(
            &SECRET,
            Purpose::Ring,
            CallId(98),
            "Desk",
            &proof,
            NOW
        ));
        assert!(!check(&SECRET, Purpose::Ring, CALL, "Desks", &proof, NOW));
        assert!(!check(
            &SECRET,
            Purpose::Ring,
            CALL,
            "Desk",
            &proof,
            NOW + PROOF_AGE + 1
        ));
        let later = proof.replacen(&NOW.to_string(), &(NOW + 1).to_string(), 1);
        assert!(!check(&SECRET, Purpose::Ring, CALL, "Desk", &later, NOW));
    }

    #[test]
    fn garbage_is_no_proof() {
        for proof in [
            "",
            "1800000000",
            "x.00",
            "1800000000.0",
            "1800000000.zz",
            "1800000000.é0",
        ] {
            assert!(!check(&SECRET, Purpose::Ring, CALL, "Desk", proof, NOW));
        }
    }
}
