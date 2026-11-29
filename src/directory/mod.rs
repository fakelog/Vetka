pub use crate::directory_contracts::{DirectoryEditor, DirectoryReader};
pub use crate::domain::{
    Ace, AceType, AdAttributes, AttributeValue, BitlockerKeyInfo, DomainInfo, EffectiveAccess,
    Entry, FsmoRoles, GroupScope, GroupType, ObjectId, ObjectKind, SavedQuery, SecurityDescriptor,
};
pub use crate::infra::demo::DemoDirectory;

/// Open a real LDAP/AD directory session when the `ldap` feature is enabled and
/// `VETKA_LDAP_URL` points at an isolated lab DC. Without the feature or without
/// the env var this returns a descriptive error (never panics, never touches the
/// network). Passwords are held only in memory for the session.
///
/// M1: read-only RootDSE/naming-context/lookup/children. Writes are M3.
#[cfg(feature = "ldap")]
pub fn open_real(url: &str, bind: &str, tls: bool) -> Result<crate::infra::ldap::LdapDirectory, String> {
    crate::infra::ldap::LdapDirectory::open(url, bind, tls)
}

#[cfg(not(feature = "ldap"))]
pub fn open_real(_url: &str, _bind: &str, _tls: bool) -> Result<crate::infra::ldap::LdapDirectory, String> {
    crate::infra::ldap::LdapDirectory::open("", "", false)
}
