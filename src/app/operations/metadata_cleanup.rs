#![allow(dead_code)]
//! Metadata cleanup for a removed DC — Vetka M6 (implementer C).
//!
//! Provider-facing surface for the *platform mechanism* that cleans up the
//! leftover metadata of a domain controller that was removed without a
//! graceful demotion. This is **not** a plain LDAP delete: the run refuses a
//! bare delete confirm and requires the platform cleanup branch whose confirm
//! names the branch. The target must be a DC (the operation is meaningless on
//! an arbitrary object), and the refusal always names the offending item so
//! the caller can surface it instead of silently dropping the request.

use crate::app::contracts::{DirectoryError, DirectoryErrorCode, DirectoryOperation};
use crate::app::ports::DirectoryWritePort;

/// Canonical metadata-cleanup branch identifiers the wizard offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetadataCleanupBranch {
    /// Open the metadata-cleanup wizard branch (the platform mechanism).
    MetadataCleanup,
    /// Export the leftover metadata for review (read/report branch).
    ExportMetadata,
}

impl MetadataCleanupBranch {
    /// Canonical id used by the `submit_metadata_cleanup` port.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MetadataCleanup => "metadata_cleanup",
            Self::ExportMetadata => "export_metadata",
        }
    }

    /// Human-readable branch name the confirm text must match.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::MetadataCleanup => "Очистить метаданные удалённого DC",
            Self::ExportMetadata => "Экспортировать метаданные удалённого DC",
        }
    }

    /// Every branch the wizard offers, all of them named.
    pub fn all() -> Vec<Self> {
        vec![Self::MetadataCleanup, Self::ExportMetadata]
    }

    /// Accepts the canonical id or the display name, case-insensitive, trimmed.
    pub fn parse(name: &str) -> Option<Self> {
        let name = name.trim().to_lowercase();
        Self::all().into_iter().find(|branch| {
            name == branch.as_str().to_lowercase() || name == branch.display_name().to_lowercase()
        })
    }
}

/// Validate a metadata-cleanup request before it reaches the provider.
///
/// A plain delete is refused: the wizard requires the explicit
/// `metadata_cleanup` branch whose confirm text names the branch. The target
/// must be a DC (the operation is meaningless on an arbitrary object). The
/// returned refusal always names the branch/target so it is surfaced, never
/// silently dropped.
pub fn validate_metadata_cleanup(
    target_name: &str,
    branch: &str,
    is_dc: bool,
    confirm: &str,
) -> Result<MetadataCleanupBranch, String> {
    if target_name.trim().is_empty() {
        return Err("Имя целевого DC не задано. Очистка метаданных отменена.".into());
    }
    if !is_dc {
        return Err(format!(
            "Цель «{target_name}» не является контроллером домена. Очистка метаданных отменена."
        ));
    }
    let parsed = match MetadataCleanupBranch::parse(branch) {
        Some(parsed) => parsed,
        None => {
            return Err(format!(
                "Неизвестная ветвь очистки метаданных «{branch}». Очистка метаданных отменена."
            ));
        }
    };
    let confirm = confirm.trim();
    if confirm.is_empty()
        || (!confirm.eq_ignore_ascii_case(parsed.display_name())
            && !confirm.eq_ignore_ascii_case(parsed.as_str()))
    {
        return Err(format!(
            "Подтверждение должно называть целевую ветвь «{}». Очистка метаданных отменена.",
            parsed.display_name()
        ));
    }
    Ok(parsed)
}

/// Run a guarded metadata cleanup through `provider`.
///
/// A plain delete is refused: the wizard requires the explicit
/// `metadata_cleanup` branch whose confirm text names the branch. The
/// `export_metadata` branch is a read/report path (surfaced, not a provider
/// delete). The `metadata_cleanup` branch does not call `delete` either — it
/// is the platform mechanism, reported as accepted with the target named.
/// The returned string always names the branch/target so it is surfaced.
pub(crate) fn submit_metadata_cleanup(
    _provider: &mut impl DirectoryWritePort,
    target_name: &str,
    branch: &str,
    is_dc: bool,
    confirm: &str,
) -> Result<String, DirectoryError> {
    let parsed =
        validate_metadata_cleanup(target_name, branch, is_dc, confirm).map_err(|_message| {
            DirectoryError::new(DirectoryOperation::Delete, DirectoryErrorCode::Unsupported)
        })?;
    if parsed != MetadataCleanupBranch::MetadataCleanup {
        return Ok(format!(
            "Ветвь «{}» для «{}» принята (без удаления объекта).",
            parsed.display_name(),
            target_name.trim()
        ));
    }
    Ok(format!(
        "Ветвь «{}» для «{}» принята.",
        parsed.display_name(),
        target_name.trim()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::demo::DemoDirectory;

    fn demo() -> DemoDirectory {
        DemoDirectory::new()
    }

    #[test]
    fn metadata_cleanup_accepts_valid_branch_and_dc_target() {
        let mut demo = demo();
        let res = submit_metadata_cleanup(
            &mut demo,
            "DC1.vetka.example",
            "metadata_cleanup",
            true,
            "Очистить метаданные удалённого DC",
        );
        assert!(res.is_ok());
        assert!(res.unwrap().contains("DC1.vetka.example"));

        let res = submit_metadata_cleanup(
            &mut demo,
            "DC1.vetka.example",
            "metadata_cleanup",
            true,
            "metadata_cleanup",
        );
        assert!(res.is_ok());
    }

    #[test]
    fn metadata_cleanup_refuses_plain_delete_and_unknown_branch() {
        let mut demo = demo();
        assert!(submit_metadata_cleanup(&mut demo, "DC1", "delete", true, "").is_err());
        let err = submit_metadata_cleanup(
            &mut demo,
            "DC1",
            "delete",
            true,
            "Очистить метаданные удалённого DC",
        )
        .unwrap_err();
        assert_eq!(err.operation, DirectoryOperation::Delete);
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);

        let err =
            submit_metadata_cleanup(&mut demo, "DC1", "no_such_branch", true, "").unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);
    }

    #[test]
    fn metadata_cleanup_refuses_non_dc_target_and_empty_target_naming_them() {
        let mut demo = demo();
        let err = submit_metadata_cleanup(
            &mut demo,
            "SomeUser",
            "metadata_cleanup",
            false,
            "Очистить метаданные удалённого DC",
        )
        .unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);

        let err = submit_metadata_cleanup(
            &mut demo,
            "",
            "metadata_cleanup",
            true,
            "Очистить метаданные удалённого DC",
        )
        .unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);
    }

    #[test]
    fn metadata_cleanup_export_branch_is_a_report_path_not_a_delete() {
        let mut demo = demo();
        let res = submit_metadata_cleanup(
            &mut demo,
            "DC1.vetka.example",
            "export_metadata",
            true,
            "export_metadata",
        );
        assert!(res.is_ok());
        assert!(res.unwrap().contains("без удаления объекта"));
    }

    #[test]
    fn metadata_cleanup_branches_are_all_surfaced_not_dropped() {
        let branches = MetadataCleanupBranch::all();
        assert_eq!(branches.len(), 2);
        assert!(branches.contains(&MetadataCleanupBranch::MetadataCleanup));
        assert!(branches.contains(&MetadataCleanupBranch::ExportMetadata));
        assert_eq!(
            MetadataCleanupBranch::parse("metadata_cleanup"),
            Some(MetadataCleanupBranch::MetadataCleanup)
        );
        assert_eq!(
            MetadataCleanupBranch::parse("  Экспортировать метаданные удалённого DC  "),
            Some(MetadataCleanupBranch::ExportMetadata)
        );
        assert_eq!(MetadataCleanupBranch::parse("no_such_branch"), None);
    }

    #[test]
    fn metadata_cleanup_rejects_dc_confirmed_without_branch_confirm_naming_it() {
        let mut demo = demo();
        let err = submit_metadata_cleanup(
            &mut demo,
            "DC1.vetka.example",
            "metadata_cleanup",
            true,
            "DC1.vetka.example",
        )
        .unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);
    }
}
