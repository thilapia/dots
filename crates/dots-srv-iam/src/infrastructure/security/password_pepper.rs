use secrecy::{ExposeSecret, SecretBox};

/// A password pepper is a construct that allows password hashes to be bound to a certain domain.
///
/// Changing or losing the password pepper makes all passwords unable to be validated.
#[derive(Debug)]
pub struct PasswordPepper(SecretBox<[u8; 32]>);

impl PasswordPepper {
    /// Construct a new password pepper.
    pub(crate) fn new(pepper: SecretBox<[u8; 32]>) -> Self {
        Self(pepper)
    }
}

impl ExposeSecret<[u8; 32]> for PasswordPepper {
    fn expose_secret(&self) -> &[u8; 32] {
        self.0.expose_secret()
    }
}
