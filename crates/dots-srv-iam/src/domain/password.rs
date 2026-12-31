use secrecy::{ExposeSecret, SecretString};

/// Represents a plain-text password of an user.
///
/// It's a zeroizable container over a [SecretString] so it is values are guaranteed to be erased
/// from memory the moment this is dropped.
///
/// And although this can be used in [Debug] contexts, the values will be shown as redacted.
#[derive(Debug)]
pub struct Password(SecretString);

impl Password {
    const MINIMUM_LENGTH: usize = 16;
    const MAXIMUM_LENGTH: usize = 512;

    /// Constructs a new password following basic format validation.
    ///
    /// Passwords must be between [Password::MINIMUM_LENGTH] and [Password::MAXIMUM_LENGTH]
    /// characters, can't be empty, and can't be blank (consisting of only whitespaces).
    pub(crate) fn new(password: SecretString) -> Result<Self, PasswordError> {
        if password.expose_secret().trim().is_empty() {
            return Err(PasswordError::Empty);
        }

        if !(Self::MINIMUM_LENGTH..=Self::MAXIMUM_LENGTH)
            .contains(&password.expose_secret().chars().count())
        {
            return Err(PasswordError::InvalidLength(
                Self::MINIMUM_LENGTH,
                Self::MAXIMUM_LENGTH,
            ));
        }

        Ok(Self(password))
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        self.0.expose_secret().as_bytes()
    }
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum PasswordError {
    #[error("the provided password was empty")]
    Empty,

    #[error("the password length must be between {0} and {1} characters")]
    InvalidLength(usize, usize),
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
    fn password_can_have_exactly_minimum_chars() {
        assert!(
            Password::new("a".repeat(Password::MINIMUM_LENGTH).into()).is_ok(),
            "a password with exactly {} chars should be built",
            Password::MINIMUM_LENGTH
        );
    }

    #[test]
    fn password_can_have_exactly_maximum_chars() {
        assert!(
            Password::new("a".repeat(Password::MAXIMUM_LENGTH).into()).is_ok(),
            "a password with {} chars should be built",
            Password::MAXIMUM_LENGTH
        );
    }

    #[test]
    fn password_length_is_measured_in_unicode_chars() {
        let password = Password::new("🔒🔒🔒🔒".into());
        assert_eq!(
            password.unwrap_err(),
            PasswordError::InvalidLength(Password::MINIMUM_LENGTH, Password::MAXIMUM_LENGTH),
            "an unicode character should account for 1 unit of length"
        );
    }

    #[test]
    fn password_cant_be_less_than_minimum_chars() {
        let invalid = Password::new("12345678".into());
        assert!(
            invalid.is_err(),
            "a password with less than {} chars cant be built",
            Password::MINIMUM_LENGTH
        );
        assert_eq!(
            invalid.err(),
            Some(PasswordError::InvalidLength(
                Password::MINIMUM_LENGTH,
                Password::MAXIMUM_LENGTH
            )),
            "a password with less than {} chars should fail with InvalidLength",
            Password::MINIMUM_LENGTH
        );
    }

    #[test]
    fn password_cant_be_more_than_maximum_chars() {
        let invalid = "0".repeat(520);
        let invalid = Password::new(invalid.into());
        assert!(
            invalid.is_err(),
            "a password with more than {} chars cant be built",
            Password::MAXIMUM_LENGTH
        );
        assert_eq!(
            invalid.err(),
            Some(PasswordError::InvalidLength(
                Password::MINIMUM_LENGTH,
                Password::MAXIMUM_LENGTH,
            )),
            "a password with more than {} chars should fail with InvalidLength",
            Password::MAXIMUM_LENGTH
        );
    }

    #[test]
    fn password_cant_consist_only_of_whitespaces() {
        let password = Password::new(" \t\n         ".into());
        assert_eq!(
            password.unwrap_err(),
            PasswordError::Empty,
            "a password consisted of blanks should not be built"
        );
    }

    #[test]
    fn password_preserves_surrounding_whitespaces_on_valid_password() {
        let password = Password::new(" thilapia12345678910 ".into());
        assert!(
            password.is_ok(),
            "a password with surrounding whitespaces should be built"
        );
        assert_eq!(
            password.unwrap().0.expose_secret(),
            " thilapia12345678910 ",
            "the whitespaces should be preserved"
        );
    }
}
