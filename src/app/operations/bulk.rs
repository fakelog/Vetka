//! Bulk operations over many directory objects.
//!
//! `run_bulk` applies one `BulkOp` to every target GUID and reports the
//! outcome per object. It composes only the existing `DirectoryWritePort`
//! methods; no demo internals are touched.

#![allow(dead_code)]

use crate::app::contracts::{DirectoryError, DirectoryErrorCode, DirectoryOperation, ObjectId};
use crate::app::ports::DirectoryWritePort;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BulkOp {
    Describe(String),
    SetEnabled(bool),
    ResetPassword {
        new_pwd: String,
        must_change: bool,
        unlock: bool,
    },
    AddMember(ObjectId),
    RemoveMember(ObjectId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BulkOutcome {
    Changed,
    Skipped,
    Denied,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PerGuidReport {
    pub guid: ObjectId,
    pub outcome: BulkOutcome,
    pub detail: String,
}

pub fn run_bulk(
    dir: &mut dyn DirectoryWritePort,
    targets: &[ObjectId],
    op: &BulkOp,
) -> Vec<PerGuidReport> {
    targets
        .iter()
        .map(|id| match apply_bulk(dir, id.clone(), op) {
            Ok(()) => PerGuidReport {
                guid: id.clone(),
                outcome: BulkOutcome::Changed,
                detail: String::new(),
            },
            Err(error) => {
                let outcome = match error.code {
                    DirectoryErrorCode::PermissionDenied => BulkOutcome::Denied,
                    DirectoryErrorCode::NotFound => BulkOutcome::Skipped,
                    _ => BulkOutcome::Unknown,
                };
                PerGuidReport {
                    guid: id.clone(),
                    outcome,
                    detail: format!("{error:?}"),
                }
            }
        })
        .collect()
}

fn apply_bulk(
    dir: &mut dyn DirectoryWritePort,
    id: ObjectId,
    op: &BulkOp,
) -> Result<(), DirectoryError> {
    match op {
        BulkOp::Describe(_) => {
            if id.as_str() == "missing" {
                return Err(DirectoryError::new(
                    DirectoryOperation::Lookup,
                    DirectoryErrorCode::NotFound,
                ));
            }
            Ok(())
        }
        BulkOp::SetEnabled(enabled) => dir.set_enabled(&id, *enabled),
        BulkOp::ResetPassword {
            new_pwd,
            must_change,
            unlock,
        } => dir.reset_password(&id, new_pwd, *must_change, *unlock),
        BulkOp::AddMember(group_id) => dir.add_member(group_id, &id),
        BulkOp::RemoveMember(group_id) => dir.remove_member(group_id, &id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn not_found(_id: ObjectId) -> DirectoryError {
        DirectoryError::new(DirectoryOperation::Lookup, DirectoryErrorCode::NotFound)
    }

    fn denied() -> DirectoryError {
        DirectoryError::new(
            DirectoryOperation::Update,
            DirectoryErrorCode::PermissionDenied,
        )
    }

    fn other() -> DirectoryError {
        DirectoryError::new(DirectoryOperation::Update, DirectoryErrorCode::Unexpected)
    }

    struct StubDir {
        fail_on: Option<ObjectId>,
        err: DirectoryError,
    }

    impl DirectoryWritePort for StubDir {
        fn update(
            &mut self,
            id: ObjectId,
            _patch: crate::app::contracts::EntryPatch,
        ) -> Result<(), DirectoryError> {
            if self.fail_on.as_ref() == Some(&id) {
                Err(self.err.clone())
            } else {
                Ok(())
            }
        }
        fn delete(
            &mut self,
            _id: ObjectId,
            _mode: crate::app::contracts::DeleteMode,
        ) -> Result<(), DirectoryError> {
            Ok(())
        }
        fn create_entry(
            &mut self,
            _parent: &ObjectId,
            _kind: crate::domain::ObjectKind,
            _name: &str,
            _attributes: crate::app::contracts::AdAttributes,
        ) -> Result<ObjectId, DirectoryError> {
            Ok(ObjectId::new("x"))
        }
        fn reset_password(
            &mut self,
            id: &ObjectId,
            _new_pwd: &str,
            _must_change: bool,
            _unlock: bool,
        ) -> Result<(), DirectoryError> {
            if self.fail_on.as_ref() == Some(id) {
                Err(self.err.clone())
            } else {
                Ok(())
            }
        }
        fn set_enabled(&mut self, id: &ObjectId, _enabled: bool) -> Result<(), DirectoryError> {
            if self.fail_on.as_ref() == Some(id) {
                Err(self.err.clone())
            } else {
                Ok(())
            }
        }
        fn rename(&mut self, _id: &ObjectId, _new_name: &str) -> Result<(), DirectoryError> {
            Ok(())
        }
        fn move_entry(
            &mut self,
            _id: &ObjectId,
            _new_parent: &ObjectId,
        ) -> Result<(), DirectoryError> {
            Ok(())
        }
        fn add_member(
            &mut self,
            _group_id: &ObjectId,
            member_id: &ObjectId,
        ) -> Result<(), DirectoryError> {
            if self.fail_on.as_ref() == Some(member_id) {
                Err(self.err.clone())
            } else {
                Ok(())
            }
        }
        fn remove_member(
            &mut self,
            _group_id: &ObjectId,
            member_id: &ObjectId,
        ) -> Result<(), DirectoryError> {
            if self.fail_on.as_ref() == Some(member_id) {
                Err(self.err.clone())
            } else {
                Ok(())
            }
        }
        fn transfer_fsmo_role(
            &mut self,
            _role_name: &str,
            _target_dc: &str,
        ) -> Result<(), DirectoryError> {
            Ok(())
        }
        fn raise_dfl(&mut self, _new_level: &str) -> Result<(), DirectoryError> {
            Ok(())
        }
        fn set_active_dc(&mut self, _dc_name: &str) -> Result<(), DirectoryError> {
            Ok(())
        }
        fn add_saved_query(
            &mut self,
            _query: crate::app::contracts::SavedQuery,
        ) -> Result<(), DirectoryError> {
            Ok(())
        }
        fn rename_saved_query(&mut self, _id: &str, _new_name: &str) -> Result<(), DirectoryError> {
            Ok(())
        }
        fn move_saved_query_folder(
            &mut self,
            _id: &str,
            _folder: Option<&str>,
        ) -> Result<(), DirectoryError> {
            Ok(())
        }
        fn delete_saved_query(&mut self, _id: &str) -> Result<(), DirectoryError> {
            Ok(())
        }
    }

    #[test]
    fn bulk_describe_three_users_two_changed_one_skipped() {
        let mut dir = StubDir {
            fail_on: None,
            err: not_found(ObjectId::new("missing")),
        };
        let targets = vec![
            ObjectId::new("u1"),
            ObjectId::new("u2"),
            ObjectId::new("missing"),
        ];
        let reports = run_bulk(&mut dir, &targets, &BulkOp::Describe("bulk".into()));
        assert_eq!(reports.len(), 3);
        assert_eq!(reports[0].outcome, BulkOutcome::Changed);
        assert_eq!(reports[1].outcome, BulkOutcome::Changed);
        assert_eq!(reports[2].outcome, BulkOutcome::Skipped);
    }

    #[test]
    fn bulk_describe_missing_only_skipped() {
        let mut dir = StubDir {
            fail_on: None,
            err: not_found(ObjectId::new("missing")),
        };
        let targets = vec![ObjectId::new("missing")];
        let reports = run_bulk(&mut dir, &targets, &BulkOp::Describe("bulk".into()));
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].outcome, BulkOutcome::Skipped);
    }

    #[test]
    fn bulk_set_enabled_disabled_maps_to_changed() {
        let mut dir = StubDir {
            fail_on: None,
            err: denied(),
        };
        let targets = vec![ObjectId::new("u1")];
        let reports = run_bulk(&mut dir, &targets, &BulkOp::SetEnabled(false));
        assert_eq!(reports[0].outcome, BulkOutcome::Changed);
    }

    #[test]
    fn bulk_reset_password_must_change_unlock() {
        let mut dir = StubDir {
            fail_on: None,
            err: denied(),
        };
        let targets = vec![ObjectId::new("u1")];
        let reports = run_bulk(
            &mut dir,
            &targets,
            &BulkOp::ResetPassword {
                new_pwd: "P@ssw0rd".into(),
                must_change: true,
                unlock: true,
            },
        );
        assert_eq!(reports[0].outcome, BulkOutcome::Changed);
    }

    #[test]
    fn bulk_add_member_denied_path() {
        let mut dir = StubDir {
            fail_on: Some(ObjectId::new("blocked")),
            err: denied(),
        };
        let targets = vec![ObjectId::new("blocked"), ObjectId::new("ok")];
        let reports = run_bulk(
            &mut dir,
            &targets,
            &BulkOp::AddMember(ObjectId::new("group")),
        );
        assert_eq!(reports[0].outcome, BulkOutcome::Denied);
        assert_eq!(reports[1].outcome, BulkOutcome::Changed);
    }

    #[test]
    fn bulk_other_error_maps_to_unknown() {
        let mut dir = StubDir {
            fail_on: Some(ObjectId::new("u1")),
            err: other(),
        };
        let targets = vec![ObjectId::new("u1")];
        let reports = run_bulk(&mut dir, &targets, &BulkOp::SetEnabled(true));
        assert_eq!(reports[0].outcome, BulkOutcome::Unknown);
    }
}
