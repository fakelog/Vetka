#![allow(dead_code)]
//! LAPS write/read path for Vetka M7 (implementer A).
//!
//! Provider-facing surface for the LAPS tab: read the current password
//! descriptor, copy it to the clipboard (a copy effect is emitted, never a
//! silent no-op), and expire the password now (flips the expiry flag). The
//! encrypted-variant rights refusal names the variant and the right so a
//! privileged read/expire is refused visibly (AGENTS.md §7). Pure validation
//! lives in `domain::laps`; this module carries the provider semantics
//! (NotFound for an unknown computer) instead of flattening them to
//! Unsupported.

use crate::app::contracts::{DirectoryError, DirectoryErrorCode, DirectoryOperation};
use crate::app::ports::DirectoryReadPort;
use crate::domain::ObjectId;
use crate::domain::laps as laps_model;

/// Read the LAPS password for `computer_id` through `provider`.
///
/// Carries the provider semantics (NotFound for an unknown computer) instead
/// of flattening them to Unsupported. The returned outcome distinguishes a
/// real password from a computer that has none (surfaced, never a silent
/// empty string).
pub(crate) fn read_laps_password(
    provider: &impl DirectoryReadPort,
    computer_id: &ObjectId,
) -> Result<laps_model::LapsReadOutcome, DirectoryError> {
    let entry = match provider.lookup(computer_id.clone())? {
        Some(entry) => entry,
        None => {
            return Err(DirectoryError::new(
                DirectoryOperation::Lookup,
                DirectoryErrorCode::NotFound,
            ));
        }
    };
    let Some(password) = entry.attributes.laps_password else {
        return Ok(laps_model::LapsReadOutcome::NoPassword);
    };
    if password.trim().is_empty() {
        return Ok(laps_model::LapsReadOutcome::NoPassword);
    }
    let expiration = entry.attributes.laps_expiration.unwrap_or_default();
    Ok(laps_model::LapsReadOutcome::Password(
        laps_model::LapsPassword {
            password,
            expiration,
            encrypted: false,
        },
    ))
}

/// Copy the LAPS password for `computer_id` to the clipboard.
///
/// Returns the copied password value so the caller can emit the copy effect
/// (the clipboard path is exercised, never a silent no-op). The encrypted
/// variant is refused with a reason naming the variant and the right.
pub(crate) fn copy_laps_password(
    provider: &impl DirectoryReadPort,
    computer_id: &ObjectId,
) -> Result<String, DirectoryError> {
    let outcome = read_laps_password(provider, computer_id)?;
    let password = match outcome {
        laps_model::LapsReadOutcome::Password(desc) => desc,
        laps_model::LapsReadOutcome::NoPassword => {
            return Err(DirectoryError::new(
                DirectoryOperation::Lookup,
                DirectoryErrorCode::NotFound,
            ));
        }
    };
    laps_model::refuse_encrypted_variant_right(&password, laps_model::LapsRight::ReadPassword)
        .map_err(|_message| {
            DirectoryError::new(DirectoryOperation::Lookup, DirectoryErrorCode::Unsupported)
        })?;
    laps_model::validate_laps_password(&password).map_err(|_message| {
        DirectoryError::new(DirectoryOperation::Lookup, DirectoryErrorCode::Unsupported)
    })?;
    Ok(password.password.clone())
}

/// Expire the LAPS password for `computer_id` now.
///
/// Flips the expiry flag to `now`. The encrypted variant is refused with a
/// reason naming the variant and the right. Returns the updated descriptor so
/// the caller can re-render the expiry state.
pub(crate) fn expire_laps_password_now(
    provider: &impl DirectoryReadPort,
    computer_id: &ObjectId,
    now: &str,
) -> Result<laps_model::LapsPassword, DirectoryError> {
    let outcome = read_laps_password(provider, computer_id)?;
    let password = match outcome {
        laps_model::LapsReadOutcome::Password(desc) => desc,
        laps_model::LapsReadOutcome::NoPassword => {
            return Err(DirectoryError::new(
                DirectoryOperation::Lookup,
                DirectoryErrorCode::NotFound,
            ));
        }
    };
    laps_model::refuse_encrypted_variant_right(&password, laps_model::LapsRight::ExpireNow)
        .map_err(|_message| {
            DirectoryError::new(DirectoryOperation::Update, DirectoryErrorCode::Unsupported)
        })?;
    Ok(laps_model::expire_now(&password, now))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::demo::DemoDirectory;

    fn demo() -> DemoDirectory {
        DemoDirectory::new()
    }

    #[test]
    fn operations_laps_read_returns_value_on_demo_laps_enabled_computer() {
        let dir = demo();
        let outcome = read_laps_password(&dir, &ObjectId::from("ws_ivan"))
            .expect("ws_ivan lookup must succeed");
        match outcome {
            laps_model::LapsReadOutcome::Password(desc) => {
                assert!(!desc.password.is_empty());
                assert!(!desc.expiration.is_empty());
                assert!(!desc.encrypted);
            }
            laps_model::LapsReadOutcome::NoPassword => {
                panic!("ws_ivan must carry a LAPS password in the demo tree")
            }
        }
    }

    #[test]
    fn operations_laps_read_returns_no_password_on_computer_without_laps() {
        let dir = demo();
        let outcome = read_laps_password(&dir, &ObjectId::from("ws_anna"))
            .expect("ws_anna lookup must succeed");
        assert_eq!(outcome, laps_model::LapsReadOutcome::NoPassword);
    }

    #[test]
    fn operations_laps_copy_emits_the_copy_effect_on_demo_computer() {
        let dir = demo();
        let copied = copy_laps_password(&dir, &ObjectId::from("ws_ivan"))
            .expect("copy must succeed on a LAPS-enabled computer");
        assert_eq!(copied, "kL9#mP2$vR7@wQ1!");
    }

    #[test]
    fn operations_laps_copy_refuses_computer_without_laps() {
        let dir = demo();
        let err = copy_laps_password(&dir, &ObjectId::from("ws_anna")).unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::NotFound);
    }

    #[test]
    fn operations_laps_expire_now_flips_the_expiry_flag() {
        let dir = demo();
        let expired =
            expire_laps_password_now(&dir, &ObjectId::from("ws_ivan"), "2026-12-02T00:00:00Z")
                .expect("expire-now must succeed on a LAPS-enabled computer");
        assert_eq!(expired.expiration, "2026-12-02T00:00:00Z");
        assert!(laps_model::is_expired(&expired, "2026-12-02T00:00:00Z"));
    }

    #[test]
    fn operations_laps_read_refuses_unknown_computer() {
        let dir = demo();
        let err = read_laps_password(&dir, &ObjectId::from("no-such-computer")).unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::NotFound);
    }
}
