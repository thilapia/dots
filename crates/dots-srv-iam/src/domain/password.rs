use secrecy::{ExposeSecret, SecretString};
use zeroize::ZeroizeOnDrop;

/// Represents a plain-text password of an user.
///
/// It's a zeroizable container over a [SecretString] so it is values are guaranteed to be erased
/// from memory the moment this is dropped.
///
/// And although this can be used in [Debug] contexts, the values will be shown as redacted.
#[derive(Debug, ZeroizeOnDrop)]
pub struct Password(SecretString);

impl Password {
    /// Constructs a new password following basic format validation.
    ///
    /// Passwords must be between 8 and 512 characters, can't be empty, and can't be blank
    /// (consisting of only whitespaces).
    pub(crate) fn new(password: SecretString) -> Result<Self, PasswordError> {
        if password.expose_secret().is_empty() {
            return Err(PasswordError::Empty);
        }

        if password.expose_secret().trim().is_empty() {
            return Err(PasswordError::Empty);
        }

        if password.expose_secret().len() < 8 || password.expose_secret().len() > 512 {
            return Err(PasswordError::InvalidLength);
        }

        Ok(Self(password))
    }
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum PasswordError {
    #[error("the provided password was empty")]
    Empty,

    #[error("the password length must be between 8 and 512 characters")]
    InvalidLength,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_cant_be_empty() {
        let password = Password::new("".into());
        assert!(password.is_err(), "an empty password cant be built");
        assert_eq!(
            password.err(),
            Some(PasswordError::Empty),
            "an empty password should fail with Empty"
        );
    }

    #[test]
    fn password_cant_be_blank() {
        let password = Password::new(" ".into());
        assert!(password.is_err(), "a blank password cant be built");
        assert_eq!(
            password.err(),
            Some(PasswordError::Empty),
            "a blank password should fail with Empty"
        )
    }

    #[test]
    fn password_cant_be_less_than_8_chars() {
        let invalid = Password::new("1234567".into());
        assert!(invalid.is_err(), "a valid password cant be built");
        assert_eq!(
            invalid.err(),
            Some(PasswordError::InvalidLength),
            "a password with less than 8 chars should fail with InvalidLength"
        );
    }

    #[test]
    fn password_cant_be_more_than_512_chars() {
        let invalid = "0".repeat(520);
        let invalid = Password::new(invalid.into());
        assert!(
            invalid.is_err(),
            "a password with more than 512 chars cant be built"
        );
        assert_eq!(
            invalid.err(),
            Some(PasswordError::InvalidLength),
            "a password with more than 512 chars should fail with InvalidLength"
        );
    }
}
