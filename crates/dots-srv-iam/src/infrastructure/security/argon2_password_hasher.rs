use crate::application::PasswordHasher;
use crate::domain::{Password, PasswordHash, PasswordHashError};
use crate::infrastructure::security::PasswordPepper;
use argon2::{
    Algorithm, Argon2, Params, PasswordHasher as _, PasswordVerifier, Version, password_hash,
};
use secrecy::ExposeSecret;

/// RFC 9106 §4, second recommended profile. Memory cost is in KiB per operation.
const PARAMS: Params = match Params::new(64 * 1024, 3, 4, Some(32)) {
    Ok(params) => params,
    Err(_) => panic!("invalid Argon2 parameters"),
};

pub struct Argon2PasswordHasher<'a>(Argon2<'a>);

impl<'a> Argon2PasswordHasher<'a> {
    pub(crate) fn new(pepper: &'a PasswordPepper) -> Result<Self, argon2::Error> {
        Argon2::new_with_secret(
            pepper.expose_secret(),
            Algorithm::Argon2id,
            Version::V0x13,
            PARAMS,
        )
        .map(Self)
    }
}

impl PasswordHasher for Argon2PasswordHasher<'_> {
    fn hash(&self, password: &Password) -> Result<PasswordHash, PasswordHashError> {
        let hash = self
            .0
            .hash_password(password.as_bytes())
            .map_err(|_| PasswordHashError::Hashing)?;
        Ok(PasswordHash::from_encoded(hash.to_string().into()))
    }

    fn verify(&self, password: &Password, hash: &PasswordHash) -> Result<(), PasswordHashError> {
        self.0
            .verify_password(password.as_bytes(), hash.encoded())
            .map_err(|error| match error {
                password_hash::Error::PasswordInvalid => PasswordHashError::Mismatch,
                _ => PasswordHashError::Verification,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use secrecy::SecretBox;

    #[test]
    fn reusable_hasher_uses_fresh_salts_and_requires_pepper() {
        let pepper = PasswordPepper::new(SecretBox::new(Box::new([42u8; 32])));
        let hasher = Argon2PasswordHasher::new(&pepper).unwrap();
        let plaintext = "a test password with spaces";
        let hash = || {
            hasher
                .hash(&Password::new(plaintext.into()).unwrap())
                .unwrap()
        };
        let first = hash();
        let encoded = first.encoded();
        assert!(encoded.starts_with("$argon2id$v=19$m=65536,t=3,p=4$"));
        assert_ne!(encoded, hash().encoded());

        let candidate = Password::new(plaintext.into()).unwrap();
        hasher.verify(&candidate, &first).unwrap();

        let wrong = Password::new("a different password".into()).unwrap();
        assert_eq!(
            hasher.verify(&wrong, &first),
            Err(PasswordHashError::Mismatch)
        );

        let malformed = PasswordHash::from_encoded("invalid PHC".into());
        assert!(matches!(
            hasher.verify(&candidate, &malformed),
            Err(PasswordHashError::Verification)
        ));
        assert!(
            Argon2::default()
                .verify_password(plaintext.as_bytes(), encoded)
                .is_err()
        );
    }
}
