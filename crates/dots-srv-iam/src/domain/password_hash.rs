use secrecy::{ExposeSecret, SecretString};

/// An encoded password hash, redacted in debug output.
#[derive(Debug)]
pub struct PasswordHash(SecretString);

impl PasswordHash {
    pub(crate) fn from_encoded(encoded: SecretString) -> Self {
        Self(encoded)
    }

    pub(crate) fn encoded(&self) -> &str {
        self.0.expose_secret()
    }
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum PasswordHashError {
    #[error("could not hash the password")]
    Hashing,

    #[error("the password does not match the stored hash")]
    Mismatch,

    #[error("could not verify the stored password hash")]
    Verification,
}
