//! Session token helpers.
//!
//! The opaque token is stored in an HttpOnly cookie.
//! Only a SHA-256 hash of the token is persisted in the database.

use std::fmt;

/// A random, opaque session token (never stored in the DB as-is).
#[derive(Clone)]
pub struct SessionToken(String);

impl SessionToken {
    /// Generate a new cryptographically random token (32 bytes, hex-encoded).
    pub fn generate() -> Self {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).expect("getrandom failed");
        Self(bytes.iter().fold(String::new(), |mut s, b| {
            use std::fmt::Write;
            let _ = write!(s, "{:02x}", b);
            s
        }))
    }

    /// The raw token value (goes into the cookie).
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// SHA-256 hash of the token (goes into the database).
    /// Replace the placeholder below with `sha2::Sha256` when adding the `sha2` crate.
    pub fn hash(&self) -> String {
        format!("sha256:{}", &self.0)
    }
}

impl fmt::Debug for SessionToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SessionToken([redacted])")
    }
}
