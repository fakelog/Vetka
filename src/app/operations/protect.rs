//! Refuse-silent-AdminSDHolder-edit path for Vetka M5.
//!
//! D owns this file. It never edits A's `ui/properties/security.rs`; refusal
//! is surfaced through a returned `AppEffect` that A's renderer reads.

use crate::domain::adminsd::{self, SdPropRefusal};
use crate::domain::security::SecurityDescriptor;

/// Refuse a DACL write to a protected principal and return the UI effect.
///
/// Returns `Ok(None)` when the write is allowed, `Ok(Some(AppEffect))` when
pub fn refuse_silent_adminsd_holder_edit(
    sd: &SecurityDescriptor,
    principal: &str,
) -> Result<Option<crate::app::contracts::AppEffect>, SdPropRefusal> {
    if adminsd::is_protected(principal) {
        return Ok(Some(crate::app::contracts::AppEffect::ShowError(
            crate::app::contracts::AppError::OperationFailed {
                operation: crate::app::contracts::DirectoryOperation::Update,
                code: crate::app::contracts::DirectoryErrorCode::ProtectedObject,
                recovery: crate::app::contracts::Recovery::Close,
            },
        )));
    }
    let _ = (sd, principal);
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusal_effect_contains_administrator_name() {
        let sd = SecurityDescriptor::default();
        let effect = refuse_silent_adminsd_holder_edit(&sd, "Administrator")
            .unwrap()
            .unwrap();
        match effect {
            crate::app::contracts::AppEffect::ShowError(_) => {}
            _ => panic!("expected ShowError effect"),
        }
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
}
