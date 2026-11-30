pub use crate::directory_contracts::{DirectoryEditor, DirectoryReader};
pub use crate::domain::schema::{
    AttributeDescriptor, ReverseRefTable, SchemaCatalog, SyntaxDescriptor,
};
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
///
/// The env gate is enforced here so the constructor is inert unless the caller
/// actually sets VETKA_LDAP_URL (and VETKA_LDAP_BIND when a bind is required).
#[cfg(feature = "ldap")]
pub fn open_real(
    _url: &str,
    _bind: &str,
    tls: bool,
) -> Result<crate::infra::ldap::LdapDirectory, String> {
    let url = match std::env::var("VETKA_LDAP_URL") {
        Ok(v) if !v.trim().is_empty() => v,
        _ => return Err("VETKA_LDAP_URL is not set; real LDAP/AD provider is inert without an isolated lab DC URL".to_string()),
    };
    let bind = std::env::var("VETKA_LDAP_BIND").unwrap_or_default();
    crate::infra::ldap::LdapDirectory::open(&url, &bind, tls)
}

#[cfg(not(feature = "ldap"))]
pub fn open_real(
    _url: &str,
    _bind: &str,
    _tls: bool,
) -> Result<crate::infra::ldap::LdapDirectory, String> {
    crate::infra::ldap::LdapDirectory::open("", "", false)
}
