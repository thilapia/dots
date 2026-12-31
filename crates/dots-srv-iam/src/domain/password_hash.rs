use crate::domain::{Password, PasswordPepper};
use argon2::{
    Algorithm, Argon2, Params, PasswordHasher as _, PasswordVerifier, Version, password_hash,
};
use secrecy::{ExposeSecret, SecretString};

/// RFC 9106 §4, second recommended profile. Memory cost is in KiB per operation.
const PARAMS: Params = match Params::new(64 * 1024, 3, 4, Some(32)) {
    Ok(params) => params,
    Err(_) => panic!("invalid Argon2 parameters"),
};

/// Create once per pepper and share across requests.
pub struct PasswordHasher<'a>(Argon2<'a>);

impl<'a> PasswordHasher<'a> {
    pub(crate) fn new(pepper: &'a PasswordPepper) -> Result<Self, PasswordHashError> {
        Argon2::new_with_secret(
            pepper.expose_secret(),
            Algorithm::Argon2id,
            Version::V0x13,
            PARAMS,
        )
        .map(Self)
        .map_err(PasswordHashError::Initialization)
    }

    pub(crate) fn hash(&self, password: Password) -> Result<PasswordHash, PasswordHashError> {
        let hash = self
            .0
            .hash_password(password.as_bytes())
            .map_err(PasswordHashError::Hashing)?;
        Ok(PasswordHash(hash.to_string().into()))
    }

    pub(crate) fn verify(
        &self,
        password: &Password,
        hash: &PasswordHash,
    ) -> Result<(), PasswordHashError> {
        self.0
            .verify_password(password.as_bytes(), hash.0.expose_secret())
            .map_err(|error| match error {
                password_hash::Error::PasswordInvalid => PasswordHashError::Mismatch,
                other => PasswordHashError::Verification(other),
            })
    }
}

/// A salted and peppered Argon2id hash encoded as a PHC string.
#[derive(Debug)]
pub struct PasswordHash(SecretString);

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum PasswordHashError {
    #[error("could not initialize the password hasher")]
    Initialization(#[source] argon2::Error),

    #[error("could not hash the password")]
    Hashing(#[source] password_hash::Error),

    #[error("the password does not match the stored hash")]
    Mismatch,

    #[error("could not verify the stored password hash")]
    Verification(#[source] password_hash::Error),
}

#[cfg(test)]
mod tests {
    use super::*;
    use argon2::PasswordVerifier;
    use secrecy::SecretBox;

    #[test]
    fn reusable_hasher_uses_fresh_salts_and_requires_pepper() {
        let pepper = PasswordPepper::new(SecretBox::new(Box::new([42u8; 32])));
        let hasher = PasswordHasher::new(&pepper).unwrap();
        let plaintext = "a test password with spaces";
        let hash = || {
            hasher
                .hash(Password::new(plaintext.into()).unwrap())
                .unwrap()
        };
        let first = hash();
        let encoded = first.0.expose_secret();
        assert!(encoded.starts_with("$argon2id$v=19$m=65536,t=3,p=4$"));
        assert_ne!(encoded, hash().0.expose_secret());

        let candidate = Password::new(plaintext.into()).unwrap();
        hasher.verify(&candidate, &first).unwrap();

        let wrong = Password::new("a different password".into()).unwrap();
        assert_eq!(
            hasher.verify(&wrong, &first),
            Err(PasswordHashError::Mismatch)
        );

        let malformed = PasswordHash("invalid PHC".into());
        assert!(matches!(
            hasher.verify(&candidate, &malformed),
            Err(PasswordHashError::Verification(_))
        ));
        assert!(
            Argon2::default()
                .verify_password(plaintext.as_bytes(), encoded)
                .is_err()
        );
    }
}
