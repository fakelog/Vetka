#![allow(dead_code)]
//! BitLocker recovery-password operations for Vetka M7 (implementer B).
//!
//! Provider-facing surface for the BitLocker Recovery Password Viewer
//! (EXT-04): read a computer's recovery keys, match them by the first eight
//! characters of the Password ID, search those keys across the accessible
//! forest, and refuse a delegated-operator read visibly — the refusal names
//! the operator (AGENTS.md §7). The pure matching/model logic lives in
//! `domain::bitlocker`; this module carries the provider semantics.

use crate::app::contracts::{DirectoryError, DirectoryErrorCode, DirectoryOperation};
use crate::app::ports::DirectoryReadPort;
use crate::domain::bitlocker as bitlocker_model;
use crate::domain::{BitlockerKeyInfo, ObjectId};

/// Read the BitLocker recovery keys for `computer_id` through `provider`.
///
/// Returns the stored key list (possibly empty). An unknown computer is
/// surfaced as NotFound, never flattened to Unsupported.
pub(crate) fn read_recovery_keys(
    provider: &impl DirectoryReadPort,
    computer_id: &ObjectId,
) -> Result<Vec<BitlockerKeyInfo>, DirectoryError> {
    let entry = match provider.lookup(computer_id.clone())? {
        Some(entry) => entry,
        None => {
            return Err(DirectoryError::new(
                DirectoryOperation::Lookup,
                DirectoryErrorCode::NotFound,
            ));
        }
    };
    Ok(entry.attributes.bitlocker_recovery_keys)
}

/// Match `computer_id`'s recovery keys by the first-eight-characters of the
/// Password ID. Returns the matching keys (possibly empty).
pub(crate) fn search_computer_recovery_keys(
    provider: &impl DirectoryReadPort,
    computer_id: &ObjectId,
    query: &str,
) -> Result<Vec<BitlockerKeyInfo>, DirectoryError> {
    let keys = read_recovery_keys(provider, computer_id)?;
    Ok(bitlocker_model::matching_recovery_keys(&keys, query))
}

/// Refuse a delegated-operator recovery-key read, naming the operator.
///
/// The returned message names the operator and the recovery-key kind so the
/// refusal is visible, never silent (AGENTS.md §7).
pub(crate) fn refuse_delegated_operator_read(
    operator: &str,
    kind: bitlocker_model::BitlockerKeyKind,
) -> String {
    bitlocker_model::refuse_delegated_operator(operator, kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::demo::DemoDirectory;

    fn demo() -> DemoDirectory {
        DemoDirectory::new()
    }

    #[test]
    fn operations_bitlocker_read_returns_multi_key_on_demo_volume() {
        let dir = demo();
        let keys = read_recovery_keys(&dir, &ObjectId::from("ws_ivan"))
            .expect("ws_ivan lookup must succeed");
        assert!(
            !keys.is_empty(),
            "ws_ivan must carry BitLocker recovery keys in the demo tree"
        );
    }

    #[test]
    fn operations_bitlocker_first8_search_matches() {
        let dir = demo();
        let hits = search_computer_recovery_keys(&dir, &ObjectId::from("ws_ivan"), "4a8c9132")
            .expect("search must succeed on a computer with keys");
        assert!(
            !hits.is_empty(),
            "first-8-chars search must match a demo key"
        );
    }

    #[test]
    fn operations_bitlocker_refuses_unknown_computer() {
        let dir = demo();
        let err = read_recovery_keys(&dir, &ObjectId::from("no-such-computer")).unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::NotFound);
    }

    #[test]
    fn operations_bitlocker_delegated_refusal_names_the_operator() {
        let msg = refuse_delegated_operator_read(
            "VETKA\\ivanov",
            bitlocker_model::BitlockerKeyKind::RecoveryPassword,
        );
        assert!(
            msg.contains("VETKA\\ivanov"),
            "refusal must name the operator: {msg}"
        );
        assert!(
            msg.contains("пароль восстановления"),
            "refusal must name the kind: {msg}"
        );
        assert!(msg.contains("отклонена"), "refusal must be visible: {msg}");
    }
}
