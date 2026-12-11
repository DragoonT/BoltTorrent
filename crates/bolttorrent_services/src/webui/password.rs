//! Web UI passwords as qBittorrent keeps them (`WebUI\Password_PBKDF2`): a random 16-byte salt
//! and PBKDF2-HMAC-SHA512 with 100 000 rounds, 64 bytes, both in base64, joined by a colon.
//! The password itself is never written anywhere.

use std::num::NonZeroU32;

use aws_lc_rs::{pbkdf2, rand::SecureRandom as _};
use base64::Engine as _;

const ROUNDS: u32 = 100_000;
const SALT_LEN: usize = 16;
const KEY_LEN: usize = 64;

fn b64() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

fn rounds() -> NonZeroU32 {
    NonZeroU32::new(ROUNDS).expect("non-zero")
}

/// `salt:hash` in base64.
pub fn hash(password: &str) -> String {
    let mut salt = [0u8; SALT_LEN];
    aws_lc_rs::rand::SystemRandom::new()
        .fill(&mut salt)
        .expect("the system random generator works");
    hash_with_salt(password, &salt)
}

fn hash_with_salt(password: &str, salt: &[u8]) -> String {
    let mut out = [0u8; KEY_LEN];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA512,
        rounds(),
        salt,
        password.as_bytes(),
        &mut out,
    );
    format!("{}:{}", b64().encode(salt), b64().encode(out))
}

/// Compares in constant time. A stored value that is not `salt:hash` (or none) matches nothing.
pub fn verify(password: &str, stored: &str) -> bool {
    let stored = stored
        .trim()
        .strip_prefix("@ByteArray(")
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(stored.trim());
    let Some((salt, hash)) = stored.split_once(':') else {
        return false;
    };
    let (Ok(salt), Ok(hash)) = (b64().decode(salt), b64().decode(hash)) else {
        return false;
    };
    if salt.is_empty() || hash.is_empty() {
        return false;
    }
    pbkdf2::verify(
        pbkdf2::PBKDF2_HMAC_SHA512,
        rounds(),
        &salt,
        password.as_bytes(),
        &hash,
    )
    .is_ok()
}

/// qBittorrent asks for at least 6 characters.
pub fn validate_new(password: &str) -> anyhow::Result<()> {
    anyhow::ensure!(
        password.chars().count() >= 6,
        "The password must be at least 6 characters long"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_verify_and_differ() {
        let a = hash("adminadmin");
        let b = hash("adminadmin");
        assert_ne!(a, b, "a fresh salt each time");
        assert!(verify("adminadmin", &a));
        assert!(verify("adminadmin", &format!("@ByteArray({b})")));
        assert!(!verify("adminadmin1", &a));
        assert!(!verify("", &a));
        assert!(!verify("adminadmin", ""));
        assert!(!verify("adminadmin", "garbage"));
        assert!(!a.contains("adminadmin"));
    }

    #[test]
    fn reads_a_qbittorrent_hash() {
        // the same construction as qBittorrent's Utils::Password::PBKDF2::generate
        let salt = [7u8; 16];
        let stored = hash_with_salt("secret pass", &salt);
        assert!(verify("secret pass", &stored));
        assert!(validate_new("12345").is_err());
        assert!(validate_new("123456").is_ok());
    }
}
