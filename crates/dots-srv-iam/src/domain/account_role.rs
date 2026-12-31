/// Represents the possible top-level roles within the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccountRole {
    /// The ultimate owner of the instance that controls other admins and users and most delicate
    /// operations.
    InstanceAdministrator,

    /// Have almost all administrative functions within the instance.
    Administrator,

    /// Standard user without administrative function access.
    User,
}
