use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};

use crate::SecurityError;

/// Argon2id password hashes in PHC format (`$argon2id$v=19$...`).
pub struct PasswordDigest;

impl PasswordDigest {
    pub const MINIMUM_LENGTH: usize = 8;

    pub fn hash(password: &str) -> Result<String, SecurityError> {
        if password.chars().count() < Self::MINIMUM_LENGTH {
            return Err(SecurityError::Hashing(format!(
                "the password needs at least {} characters",
                Self::MINIMUM_LENGTH
            )));
        }
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|error| SecurityError::Hashing(error.to_string()))
    }

    pub fn verify(password: &str, stored_hash: &str) -> bool {
        PasswordHash::new(stored_hash).is_ok_and(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
    }
}
