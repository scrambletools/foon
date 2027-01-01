//! HMAC from the system's own encryption on Apple's systems, and from aws-lc elsewhere.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hash {
    Sha1,
    Sha256,
}

#[cfg(not(target_vendor = "apple"))]
mod system {
    use aws_lc_rs::hmac;

    use super::Hash;

    fn key(hash: Hash, key: &[u8]) -> hmac::Key {
        let algorithm = match hash {
            Hash::Sha1 => hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY,
            Hash::Sha256 => hmac::HMAC_SHA256,
        };
        hmac::Key::new(algorithm, key)
    }

    pub(crate) fn sign(hash: Hash, with: &[u8], data: &[u8]) -> Vec<u8> {
        hmac::sign(&key(hash, with), data).as_ref().to_vec()
    }

    pub(crate) fn verify(hash: Hash, with: &[u8], data: &[u8], tag: &[u8]) -> bool {
        hmac::verify(&key(hash, with), data, tag).is_ok()
    }
}

#[cfg(target_vendor = "apple")]
#[allow(unsafe_code)]
mod system {
    use std::ffi::{c_int, c_void};

    use super::Hash;

    unsafe extern "C" {
        fn CCHmac(
            algorithm: u32,
            key: *const c_void,
            key_length: usize,
            data: *const c_void,
            data_length: usize,
            out: *mut c_void,
        );
        fn timingsafe_bcmp(one: *const c_void, other: *const c_void, length: usize) -> c_int;
    }

    pub(crate) fn sign(hash: Hash, key: &[u8], data: &[u8]) -> Vec<u8> {
        // CommonHMAC.h's kCCHmacAlgSHA1 and kCCHmacAlgSHA256, and their lengths.
        let (algorithm, length) = match hash {
            Hash::Sha1 => (0, 20),
            Hash::Sha256 => (2, 32),
        };
        let mut tag = vec![0; length];
        // SAFETY: each pointer goes with its slice's length, and `tag` is as long as the hash.
        unsafe {
            CCHmac(
                algorithm,
                key.as_ptr().cast(),
                key.len(),
                data.as_ptr().cast(),
                data.len(),
                tag.as_mut_ptr().cast(),
            );
        }
        tag
    }

    pub(crate) fn verify(hash: Hash, key: &[u8], data: &[u8], tag: &[u8]) -> bool {
        let right = sign(hash, key, data);
        // SAFETY: both are `right.len()` bytes long.
        right.len() == tag.len()
            && unsafe {
                timingsafe_bcmp(right.as_ptr().cast(), tag.as_ptr().cast(), right.len()) == 0
            }
    }
}

pub(crate) use system::{sign, verify};

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    #[test]
    fn tags_are_those_of_rfc_2202_and_rfc_4231() {
        let data = b"what do ya want for nothing?";
        for (hash, wanted) in [
            (Hash::Sha1, "effcdf6ae5eb2fa2d27416d5f184df9c259a7c79"),
            (
                Hash::Sha256,
                "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
            ),
        ] {
            let tag = sign(hash, b"Jefe", data);
            assert_eq!(hex(&tag), wanted);
            assert!(verify(hash, b"Jefe", data, &tag));
            assert!(!verify(hash, b"jefe", data, &tag));
            assert!(!verify(hash, b"Jefe", data, &tag[1..]));
            assert!(!verify(hash, b"Jefe", data, &[]));
        }
    }
}
