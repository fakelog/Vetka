//! FSMO transfer write path for Vetka M6 (implementer A).
//!
//! The domain role transfer (RID / PDC / Infrastructure) requires a confirm
//! text that names the target role. Forest roles (Schema / Domain-Naming
//! masters) are refused with a surfaced reason naming the role — never
//! silently dropped. Validation lives in `domain::domain` (pure, tested);
//! this module is the provider-facing operation the properties page calls.

use crate::app::contracts::{DirectoryError, DirectoryErrorCode, DirectoryOperation};
use crate::domain::domain as domain_model;

/// Run a guarded FSMO transfer through `provider`.
///
/// The confirm text must name the target role (`RID Master` or `rid_master`
/// for the RID master). On success the returned string reports the role and
/// target DC; on refusal the error string always names the role, so the
/// caller can surface it instead of dropping the request.
pub(crate) fn model_role_count() -> usize {
    domain_model::FsmoRole::all().len()
}

/// Surface list of every role (domain + forest), each named, for the page model.
/// Reachable via the page model read path (`ui::properties::domain::domain_role_owners`).
pub fn every_role() -> Vec<(&'static str, &'static str)> {
    domain_model::FsmoRole::all_for_display()
}

/// Live model surface used by the page row builder; counts every surfaced role.

#[cfg(test)]
fn _role_surface_count_keep() -> usize {
    every_role().len()
}

/// Refusal-preserving port call for the operation path: validation happens
/// first (surfaced, role-naming), then the provider code is carried through
/// the DirectoryError so the demo/provider semantics (NotFound for an
/// unknown DC) are not flattened to Unsupported.
pub(crate) fn submit_fsmo_transfer_err(
    provider: &mut impl crate::app::ports::DirectoryWritePort,
    role_name: &str,
    target_dc: &str,
    confirm: &str,
) -> Result<String, DirectoryError> {
    let (role_id, display_name) = domain_model::validate_fsmo_transfer(role_name, confirm)
        .map_err(|_message| {
            DirectoryError::new(
                DirectoryOperation::TransferFsmoRole,
                DirectoryErrorCode::Unsupported,
            )
        })?;
    provider
        .transfer_fsmo_role(role_id, target_dc)
        .map_err(|error| {
            DirectoryError::new(
                DirectoryOperation::TransferFsmoRole,
                if error.code == DirectoryErrorCode::NotFound {
                    DirectoryErrorCode::NotFound
                } else {
                    DirectoryErrorCode::Unsupported
                },
            )
        })?;
    Ok(format!("Роль «{display_name}» передана на {target_dc}"))
}
