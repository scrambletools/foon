//! The names and keys a mailbox and its links go by, written in lowercase base32.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";

/// Text that is not an ID of the kind asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadId;

impl fmt::Display for BadId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("not a valid ID")
    }
}

impl std::error::Error for BadId {}

fn encode(bytes: &[u8]) -> String {
    let mut text = String::with_capacity((bytes.len() * 8).div_ceil(5));
    let mut buffer: u32 = 0;
    let mut bits = 0;
    for byte in bytes {
        buffer = ((buffer << 8) | u32::from(*byte)) & 0xffff;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            text.push(char::from(ALPHABET[((buffer >> bits) & 31) as usize]));
        }
    }
    if bits > 0 {
        text.push(char::from(ALPHABET[((buffer << (5 - bits)) & 31) as usize]));
    }
    text
}

fn decode<const BYTES: usize>(text: &str) -> Option<[u8; BYTES]> {
    if text.len() != (BYTES * 8).div_ceil(5) {
        return None;
    }
    let mut bytes = [0u8; BYTES];
    let mut buffer: u32 = 0;
    let mut bits = 0;
    let mut filled = 0;
    for character in text.bytes() {
        let lower = character.to_ascii_lowercase();
        let value = ALPHABET.iter().position(|letter| *letter == lower)? as u32;
        buffer = ((buffer << 5) | value) & 0xffff;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            bytes[filled] = ((buffer >> bits) & 0xff) as u8;
            filled += 1;
        }
    }
    // The last letter's unused bits must be zero, so each value has one spelling.
    (buffer & ((1 << bits) - 1) == 0).then_some(bytes)
}

macro_rules! base32_id {
    ($(#[$meta:meta])* $name:ident, $bytes:expr) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(pub [u8; $bytes]);

        impl $name {
            pub const BYTES: usize = $bytes;
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&encode(&self.0))
            }
        }

        impl FromStr for $name {
            type Err = BadId;

            fn from_str(text: &str) -> Result<Self, BadId> {
                decode(text).map(Self).ok_or(BadId)
            }
        }

        impl TryFrom<String> for $name {
            type Error = BadId;

            fn try_from(text: String) -> Result<Self, BadId> {
                text.parse()
            }
        }

        impl From<$name> for String {
            fn from(id: $name) -> String {
                id.to_string()
            }
        }
    };
}

base32_id!(
    /// A mailbox's name on the service, chosen by the service as it makes the mailbox.
    MailboxId,
    10
);

base32_id!(
    /// A link's name within its mailbox, chosen by the mailbox.
    LinkId,
    10
);

base32_id!(
    /// What opens a mailbox to its owner; only the owner's app keeps it.
    Key,
    32
);

base32_id!(
    /// The hash of a mailbox's key, which is all the mailbox keeps of it.
    KeyHash,
    32
);

base32_id!(
    /// A link's secret, made by the app that makes the link; it never reaches the service.
    Secret,
    16
);

impl fmt::Debug for MailboxId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "MailboxId({self})")
    }
}

impl fmt::Debug for LinkId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "LinkId({self})")
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Key(..)")
    }
}

impl fmt::Debug for KeyHash {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "KeyHash({self})")
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Secret(..)")
    }
}

impl Key {
    pub fn hash(&self) -> KeyHash {
        let mut hash = [0u8; KeyHash::BYTES];
        hash.copy_from_slice(&Sha256::digest(self.0));
        KeyHash(hash)
    }

    /// The `Authorization` header's value that opens the mailbox.
    pub fn bearer(&self) -> String {
        format!("Bearer {self}")
    }

    /// The key in an `Authorization` header's value.
    pub fn from_bearer(header: &str) -> Option<Key> {
        let (scheme, key) = header.trim().split_once(' ')?;
        scheme
            .eq_ignore_ascii_case("bearer")
            .then(|| key.trim().parse().ok())
            .flatten()
    }
}

/// A call's own number, chosen at random by the caller, both sides the same.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CallId(pub u64);

impl fmt::Display for CallId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:016x}", self.0)
    }
}

impl fmt::Debug for CallId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "CallId({self})")
    }
}

impl FromStr for CallId {
    type Err = BadId;

    fn from_str(text: &str) -> Result<Self, BadId> {
        if text.len() != 16 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(BadId);
        }
        u64::from_str_radix(text, 16).map(CallId).map_err(|_| BadId)
    }
}

impl TryFrom<String> for CallId {
    type Error = BadId;

    fn try_from(text: String) -> Result<Self, BadId> {
        text.parse()
    }
}

impl From<CallId> for String {
    fn from(id: CallId) -> String {
        id.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base32_matches_rfc_4648() {
        assert_eq!(encode(b"foobar"), "mzxw6ytboi");
        assert_eq!(encode(b"f"), "my");
        assert_eq!(decode::<6>("mzxw6ytboi"), Some(*b"foobar"));
    }

    #[test]
    fn ids_go_round_and_take_capitals() {
        let secret = Secret([0xa5; 16]);
        let text = secret.to_string();
        assert_eq!(text.len(), 26);
        assert_eq!(text.parse::<Secret>(), Ok(secret));
        assert_eq!(text.to_uppercase().parse::<Secret>(), Ok(secret));
        let mailbox = MailboxId([1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        assert_eq!(mailbox.to_string().len(), 16);
        assert_eq!(mailbox.to_string().parse::<MailboxId>(), Ok(mailbox));
        assert_eq!(Key([7; 32]).to_string().len(), 52);
    }

    #[test]
    fn ids_refuse_wrong_lengths_letters_and_spare_bits() {
        assert_eq!("abc".parse::<LinkId>(), Err(BadId));
        assert_eq!("aaaaaaaaaaaaaaa1".parse::<LinkId>(), Err(BadId));
        // 26 letters carry 130 bits, so the last letter's two spare bits must be zero.
        let mut text = Secret([0; 16]).to_string();
        text.replace_range(25.., "b");
        assert_eq!(text.parse::<Secret>(), Err(BadId));
    }

    #[test]
    fn secrets_and_keys_stay_out_of_debug() {
        assert_eq!(format!("{:?}", Secret([9; 16])), "Secret(..)");
        assert_eq!(format!("{:?}", Key([9; 32])), "Key(..)");
    }

    #[test]
    fn bearer_goes_round() {
        let key = Key([42; 32]);
        assert_eq!(Key::from_bearer(&key.bearer()), Some(key));
        assert_eq!(Key::from_bearer(&format!("bearer  {key} ")), Some(key));
        assert_eq!(Key::from_bearer(&format!("Basic {key}")), None);
        assert_ne!(key.hash(), Key([43; 32]).hash());
    }

    #[test]
    fn call_ids_are_sixteen_hex_digits() {
        let call = CallId(0xff);
        assert_eq!(call.to_string(), "00000000000000ff");
        assert_eq!("00000000000000FF".parse::<CallId>(), Ok(call));
        assert_eq!("ff".parse::<CallId>(), Err(BadId));
        assert_eq!("+000000000000000".parse::<CallId>(), Err(BadId));
    }
}
