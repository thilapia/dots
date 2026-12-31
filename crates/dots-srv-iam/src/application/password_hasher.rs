use crate::domain::{Password, PasswordHash, PasswordHashError};

/// Hashes passwords for storage and verifies them during authentication.
///
/// Each call to [`Self::hash`] uses a fresh random salt, so the same password can produce different
/// hashes.
///
/// Use [`Self::verify`] to check a password.
pub trait PasswordHasher {
    /// Creates an encoded [`PasswordHash`] containing the salt and hashing parameters.
    ///
    /// Returns [`PasswordHashError::Hashing`] if the hash cannot be generated.
    fn hash(&self, password: &Password) -> Result<PasswordHash, PasswordHashError>;

    /// Returns `Ok(())` if the supplied password matches the stored hash.
    ///
    /// Returns [`PasswordHashError::Mismatch`] if the password does not match, or
    /// [`PasswordHashError::Verification`] if verification cannot be completed, for example because
    /// the stored hash is malformed.
    fn verify(&self, password: &Password, hash: &PasswordHash) -> Result<(), PasswordHashError>;
}
