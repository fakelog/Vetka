//! Refuse-silent-AdminSDHolder-edit path for Vetka M5.
//!
//! D owns this file. It never edits A's `ui/properties/security.rs`; refusal
//! is surfaced through a returned `AppEffect`/typed error that A's renderer
//! reads.

use crate::domain::adminsd::{self, SdPropRefusal};
use crate::domain::security::SecurityDescriptor;

/// Refuse a DACL write to a protected principal and surface the refusal.
///
/// Delegates to the domain core `adminsd::refuse_protected_dacl`, so a write
/// aimed at a protected principal (Administrator / Domain Admins / Enterprise
/// Admins, case-insensitive) is refused with the typed `Err(SdPropRefusal)`
/// that **names the protected principal**. The refusal is never dropped and
/// never silently applied to AdminSDHolder — the caller must map the
/// `SdPropRefusal` to a user-visible message carrying `SdPropRefusal.principal`.
/// Allowed writes (non-protected principals) return `Ok(None)`.
pub fn refuse_silent_adminsd_holder_edit(
    sd: &SecurityDescriptor,
    principal: &str,
) -> Result<Option<crate::app::contracts::AppEffect>, SdPropRefusal> {
    adminsd::refuse_protected_dacl(sd, principal)?;
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusal_surfaces_typed_error_naming_administrator() {
        let sd = SecurityDescriptor::default();
        let err = refuse_silent_adminsd_holder_edit(&sd, "Administrator").unwrap_err();
        assert_eq!(err.principal, "Administrator");
    }

    #[test]
    fn refusal_surfaces_typed_error_naming_domain_admins() {
        let sd = SecurityDescriptor::default();
        let err = refuse_silent_adminsd_holder_edit(&sd, "Domain Admins").unwrap_err();
        assert_eq!(err.principal, "Domain Admins");
    }

    #[test]
    fn refusal_is_case_insensitive_and_preserves_name() {
        let sd = SecurityDescriptor::default();
        let err = refuse_silent_adminsd_holder_edit(&sd, "enterprise admins").unwrap_err();
        assert_eq!(err.principal, "enterprise admins");
    }

    #[test]
    fn non_protected_demo_user_succeeds() {
        let sd = SecurityDescriptor::default();
        assert!(
            refuse_silent_adminsd_holder_edit(&sd, "demo_user")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn ordinary_demo_principal_is_not_refused() {
        let sd = SecurityDescriptor::default();
        assert!(refuse_silent_adminsd_holder_edit(&sd, "helpdesk").is_ok());
    }
}
