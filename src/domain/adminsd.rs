// AdminSDHolder / SDProp protection for Vetka M5.
//
// A write to a protected principal's ACL is refused and surfaced to the UI
// (never a silent AdminSDHolder edit).

use crate::domain::security::SecurityDescriptor;

/// Principals whose ACL is protected by AdminSDHolder / SDProp.
pub const PROTECTED_PRINCIPALS: &[&str] = &["Administrator", "Domain Admins", "Enterprise Admins"];

/// Refusal returned when a write targets a protected principal.
///
/// Carries the name of the protected principal so the refusal can be
/// surfaced to the user naming exactly who is protected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdPropRefusal {
    pub principal: String,
}

/// Check whether `principal` is protected by AdminSDHolder.
pub fn is_protected(principal: &str) -> bool {
    PROTECTED_PRINCIPALS
        .iter()
        .any(|p| p.eq_ignore_ascii_case(principal))
}

/// Refuse a DACL write to a protected principal.
///
/// Returns `Ok(())` for non-protected principals and `Err(SdPropRefusal)` for
/// protected ones. The returned `SdPropRefusal` names the protected
/// principal so the caller can surface it (never a silent AdminSDHolder edit).
pub fn refuse_protected_dacl(
    sd: &SecurityDescriptor,
    principal: &str,
) -> Result<(), SdPropRefusal> {
    if is_protected(principal) {
        return Err(SdPropRefusal {
            principal: principal.to_string(),
        });
    }
    let _ = sd;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn administrator_is_protected() {
        assert!(is_protected("Administrator"));
    }

    #[test]
    fn domain_admins_is_protected() {
        assert!(is_protected("Domain Admins"));
    }

    #[test]
    fn enterprise_admins_is_protected() {
        assert!(is_protected("Enterprise Admins"));
    }

    #[test]
    fn protection_is_case_insensitive() {
        assert!(is_protected("administrator"));
        assert!(is_protected("DOMAIN ADMINS"));
        assert!(is_protected("enterprise admins"));
    }

    #[test]
    fn non_protected_demo_user_is_not_protected() {
        assert!(!is_protected("demo_user"));
        assert!(!is_protected("helpdesk"));
    }

    #[test]
    fn refuse_dacl_on_administrator_returns_refusal_with_name() {
        let sd = SecurityDescriptor::default();
        let err = refuse_protected_dacl(&sd, "Administrator").unwrap_err();
        assert_eq!(err.principal, "Administrator");
    }

    #[test]
    fn refuse_dacl_on_domain_admins_preserves_name() {
        let sd = SecurityDescriptor::default();
        let err = refuse_protected_dacl(&sd, "Domain Admins").unwrap_err();
        assert_eq!(err.principal, "Domain Admins");
    }

    #[test]
    fn refuse_dacl_on_non_protected_user_succeeds() {
        let sd = SecurityDescriptor::default();
        assert!(refuse_protected_dacl(&sd, "demo_user").is_ok());
    }
}
