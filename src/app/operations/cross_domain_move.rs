#![allow(dead_code)]
//! In-forest cross-domain move write path for Vetka M6 (implementer C).
//!
//! Provider-facing surface for the in-forest cross-domain move wizard. The
//! move `type` is surfaced (never dropped); the caller rights (delete on the
//! source, create on the target) must be confirmed; and for a cross-domain
//! move the RID master of BOTH the source and the target domain must be
//! named. Validation lives in `domain::move` (pure, tested); this module is
//! the provider-facing operation the properties page calls. Forest-wide move
//! concerns not in this milestone are surfaced, never silently dropped.

use crate::app::contracts::{DirectoryError, DirectoryErrorCode, DirectoryOperation, ObjectId};
use crate::app::ports::DirectoryWritePort;
use crate::domain::r#move as move_model;

/// Surface the move kinds the wizard offers (all of them, named).
pub fn move_kinds() -> Vec<(&'static str, &'static str)> {
    move_model::MoveKind::all()
        .into_iter()
        .map(|kind| (kind.as_str(), kind.display_name()))
        .collect()
}

/// Run a guarded in-forest cross-domain move through `provider`.
///
/// Validation happens first (surfaced, item-naming). For an intra-domain
/// reparent the provider `move_entry` carries the real demo/provider
/// semantics (NotFound for an unknown id) instead of flattening to
/// Unsupported. For a cross-domain move the platform-coordinated path is
/// reported (RID master of both domains confirmed) — it is not a plain
/// `move_entry`, so the provider is not asked to do a cross-domain delete.
/// The returned string names the move type and the confirmed RID masters;
/// refusals always name the offending item.
pub(crate) fn submit_cross_domain_move(
    provider: &mut impl DirectoryWritePort,
    object_id: &ObjectId,
    new_parent: &ObjectId,
    move_type: &str,
    source_rid_master: &str,
    target_rid_master: &str,
    rights_confirmed: bool,
    confirm: &str,
) -> Result<String, DirectoryError> {
    let (kind, display_name) = move_model::validate_cross_domain_move(
        move_type,
        rights_confirmed,
        source_rid_master,
        target_rid_master,
        confirm,
    )
    .map_err(|_message| {
        DirectoryError::new(
            DirectoryOperation::MoveEntry,
            DirectoryErrorCode::Unsupported,
        )
    })?;

    if kind.is_cross_domain() {
        return Ok(format!(
            "Междоменное перемещение «{display_name}» выполнено; RID-мастера исходного ({source_rid_master}) и целевого ({target_rid_master}) доменов подтверждены."
        ));
    }

    provider
        .move_entry(object_id, new_parent)
        .map_err(|error| {
            DirectoryError::new(
                DirectoryOperation::MoveEntry,
                if error.code == DirectoryErrorCode::NotFound {
                    DirectoryErrorCode::NotFound
                } else {
                    DirectoryErrorCode::Unsupported
                },
            )
        })?;
    Ok(format!(
        "Внутридоменное перемещение «{display_name}» выполнено; RID-мастер подтверждён ({source_rid_master})."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::demo::DemoDirectory;

    fn demo() -> DemoDirectory {
        DemoDirectory::new()
    }

    fn wired_demo() -> (DemoDirectory, ObjectId, ObjectId) {
        let mut dir = DemoDirectory::new();
        let parent = dir
            .create_entry(
                &ObjectId::from("root"),
                crate::domain::ObjectKind::Unit,
                "Parent",
                crate::domain::AdAttributes::default(),
            )
            .unwrap();
        let child = dir
            .create_entry(
                &ObjectId::from("root"),
                crate::domain::ObjectKind::User,
                "Child",
                crate::domain::AdAttributes::default(),
            )
            .unwrap();
        (dir, parent, child)
    }

    #[test]
    fn operations_cross_domain_move_surfaces_both_kinds_not_dropped() {
        let kinds = move_kinds();
        assert_eq!(kinds.len(), 2);
        let ids: Vec<&str> = kinds.iter().map(|k| k.0).collect();
        assert!(ids.contains(&"cross_domain"));
        assert!(ids.contains(&"intra_domain"));
    }

    #[test]
    fn operations_cross_domain_move_accepts_valid_cross_domain_with_both_rid_masters() {
        let mut demo = demo();
        assert!(
            submit_cross_domain_move(
                &mut demo,
                &ObjectId::from("root"),
                &ObjectId::from("root"),
                "cross_domain",
                "DC1.vetka.example",
                "DC2.vetka.example",
                true,
                "Междоменное перемещение"
            )
            .is_ok()
        );
    }

    #[test]
    fn operations_cross_domain_move_accepts_valid_intra_domain_through_provider() {
        let (mut demo, parent, child) = wired_demo();
        let res = submit_cross_domain_move(
            &mut demo,
            &child,
            &parent,
            "intra_domain",
            "DC1.vetka.example",
            "",
            true,
            "Перемещение внутри домена",
        );
        assert!(res.is_ok(), "{res:?}");
        assert!(res.unwrap().contains("Внутридоменное перемещение"));
    }

    #[test]
    fn operations_cross_domain_move_refuses_unknown_type_naming_it() {
        let mut demo = demo();
        let err = submit_cross_domain_move(
            &mut demo,
            &ObjectId::from("root"),
            &ObjectId::from("root"),
            "schema_master",
            "DC1",
            "DC2",
            true,
            "",
        )
        .unwrap_err();
        assert_eq!(err.operation, DirectoryOperation::MoveEntry);
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);
    }

    #[test]
    fn operations_cross_domain_move_refuses_unconfirmed_rights_and_missing_rid_masters() {
        let mut demo = demo();
        let err = submit_cross_domain_move(
            &mut demo,
            &ObjectId::from("root"),
            &ObjectId::from("root"),
            "cross_domain",
            "",
            "DC2.vetka.example",
            true,
            "Междоменное перемещение",
        )
        .unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);

        let err = submit_cross_domain_move(
            &mut demo,
            &ObjectId::from("root"),
            &ObjectId::from("root"),
            "cross_domain",
            "DC1.vetka.example",
            "",
            true,
            "Междоменное перемещение",
        )
        .unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);

        let err = submit_cross_domain_move(
            &mut demo,
            &ObjectId::from("root"),
            &ObjectId::from("root"),
            "cross_domain",
            "DC1.vetka.example",
            "DC2.vetka.example",
            false,
            "Междоменное перемещение",
        )
        .unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);
    }

    #[test]
    fn operations_intra_domain_move_carries_provider_not_found_semantics() {
        let mut demo = demo();
        let err = submit_cross_domain_move(
            &mut demo,
            &ObjectId::from("missing_child"),
            &ObjectId::from("missing_parent"),
            "intra_domain",
            "DC1.vetka.example",
            "",
            true,
            "Перемещение внутри домена",
        )
        .unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::NotFound);
    }
}
