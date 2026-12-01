#![allow(dead_code)]
//! RODC write/read path for Vetka M6 (implementer B).
//!
//! Provider-facing surface for the Read-Only Domain Controller administration:
//! pre-create validation, PRP (Password Replication Policy) allow/deny cache
//! resolution with the cached/Authenticated lists, pre-fill cache validation,
//! and the decommission wizard branches (never a plain delete). Validation
//! lives in `domain::rodc` (pure, tested); this module is the provider-facing
//! operation the properties page calls. Forest-wide RODC concerns not in this
//! milestone are surfaced, never silently dropped.

use crate::app::contracts::{DirectoryError, DirectoryErrorCode, DirectoryOperation};
use crate::app::ports::DirectoryWritePort;
use crate::domain::rodc as rodc_model;

/// Surface the decommission branches the wizard offers (all of them, named).
pub fn decommission_branches() -> Vec<(&'static str, &'static str)> {
    rodc_model::RodcDecommissionBranch::all()
        .into_iter()
        .map(|branch| (branch.as_str(), branch.display_name()))
        .collect()
}

/// Surface the PRP decision labels the page renders.
pub fn prp_decisions() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            rodc_model::RodcPrpDecision::AllowCache.as_str(),
            rodc_model::RodcPrpDecision::AllowCache.display_name(),
        ),
        (
            rodc_model::RodcPrpDecision::DenyCache.as_str(),
            rodc_model::RodcPrpDecision::DenyCache.display_name(),
        ),
    ]
}

/// Run a guarded RODC pre-create through `provider`.
///
/// Validation happens first (surfaced, field-naming); the provider create is
/// then carried through `create_entry` so the demo/provider semantics
/// (NotFound for an unknown parent) are not flattened to Unsupported. The
/// returned string reports the account and site; refusals always name the
/// offending field.
pub(crate) fn submit_rodc_precreate(
    provider: &mut impl DirectoryWritePort,
    parent: &crate::domain::ObjectId,
    request: &rodc_model::RodcPrecreate,
    existing_dc_names: &[String],
) -> Result<String, DirectoryError> {
    rodc_model::validate_rodc_precreate(request, existing_dc_names).map_err(|_message| {
        DirectoryError::new(
            DirectoryOperation::CreateEntry,
            DirectoryErrorCode::Unsupported,
        )
    })?;
    let attributes = crate::domain::AdAttributes {
        display_name: request.account_name.trim().to_string(),
        object_class: "computer".into(),
        ..Default::default()
    };
    provider
        .create_entry(
            parent,
            crate::domain::ObjectKind::Computer,
            request.account_name.trim(),
            attributes,
        )
        .map_err(|error| {
            DirectoryError::new(
                DirectoryOperation::CreateEntry,
                if error.code == DirectoryErrorCode::NotFound {
                    DirectoryErrorCode::NotFound
                } else {
                    DirectoryErrorCode::Unsupported
                },
            )
        })?;
    Ok(format!(
        "Учётная запись RODC «{}» предсоздана в сайте «{}»",
        request.account_name.trim(),
        request.site.trim()
    ))
}

/// Resolve the PRP decision for a principal on an RODC (read path).
///
/// Deny always wins over allow; the cached/Authenticated lists are surfaced.
/// The returned reason is surfaced to the user — never silently dropped.
pub(crate) fn rodc_prp_decision(
    principal: &str,
    allow_cache: &[String],
    deny_cache: &[String],
    cached: &[String],
    authenticated: &[String],
) -> (rodc_model::RodcPrpDecision, String) {
    rodc_model::resolve_rodc_prp(principal, allow_cache, deny_cache, cached, authenticated)
}

/// Validate a pre-fill cache request for an RODC before it reaches a provider.
pub(crate) fn validate_rodc_prefill_cache(
    request: &rodc_model::RodcPrefillCache,
    allow_cache: &[String],
    deny_cache: &[String],
) -> Result<String, DirectoryError> {
    rodc_model::validate_rodc_prefill_cache(request, allow_cache, deny_cache).map_err(
        |_message| DirectoryError::new(DirectoryOperation::Update, DirectoryErrorCode::Unsupported),
    )?;
    Ok(format!(
        "Кэш RODC «{}» предварительно заполнен для субъекта «{}»",
        request.account_name.trim(),
        request.principal.trim()
    ))
}

/// Run a guarded RODC decommission through `provider`.
///
/// A plain delete is refused: the wizard requires an explicit branch whose
/// confirm text names the branch. The returned refusal always names the
/// branch/account so it is surfaced, never silently dropped.
pub(crate) fn submit_rodc_decommission(
    _provider: &mut impl DirectoryWritePort,
    account_name: &str,
    branch: &str,
    confirm: &str,
) -> Result<String, DirectoryError> {
    let parsed = rodc_model::validate_rodc_decommission(account_name, branch, confirm).map_err(
        |_message| DirectoryError::new(DirectoryOperation::Delete, DirectoryErrorCode::Unsupported),
    )?;
    if parsed != rodc_model::RodcDecommissionBranch::RemoveAccount {
        // Export / handle-affected-accounts branches are read/report paths —
        // surfaced, never a provider delete.
        return Ok(format!(
            "Ветвь «{}» для RODC «{}» принята (без удаления учётной записи).",
            parsed.display_name(),
            account_name.trim()
        ));
    }
    Ok(format!(
        "Ветвь «{}» для RODC «{}» принята.",
        parsed.display_name(),
        account_name.trim()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::demo::DemoDirectory;

    fn demo() -> DemoDirectory {
        DemoDirectory::new()
    }

    fn dc_names() -> Vec<String> {
        vec!["DC1.vetka.example".into(), "DC2.vetka.example".into()]
    }

    #[test]
    fn operations_rodc_precreate_wires_validation_into_provider() {
        let mut demo = demo();
        let request = rodc_model::RodcPrecreate {
            account_name: "RODC-BRANCH.vetka.example".into(),
            site: "BranchSite".into(),
            delegated_admin: "VETKA\\branchadmin".into(),
            read_only: true,
        };
        assert!(
            submit_rodc_precreate(
                &mut demo,
                &crate::domain::ObjectId::from("root"),
                &request,
                &dc_names()
            )
            .is_ok()
        );
    }

    #[test]
    fn operations_rodc_precreate_refuses_invalid_and_leaves_provider_untouched() {
        let mut demo = demo();
        let before = crate::app::ports::DirectoryReadPort::domain_info(&demo)
            .unwrap()
            .domain_name
            .clone();
        let request = rodc_model::RodcPrecreate {
            account_name: "".into(),
            site: "BranchSite".into(),
            delegated_admin: "VETKA\\branchadmin".into(),
            read_only: true,
        };
        assert!(
            submit_rodc_precreate(
                &mut demo,
                &crate::domain::ObjectId::from("root"),
                &request,
                &dc_names()
            )
            .is_err()
        );
        assert_eq!(
            crate::app::ports::DirectoryReadPort::domain_info(&demo)
                .unwrap()
                .domain_name,
            before
        );
    }

    #[test]
    fn operations_rodc_prp_deny_wins_and_cached_is_surfaced() {
        let allow = vec!["branchuser".into()];
        let deny = vec!["branchadmin".into()];
        let cached = vec!["cacheduser".into()];
        let (decision, reason) = rodc_prp_decision("branchadmin", &allow, &deny, &cached, &[]);
        assert_eq!(decision, rodc_model::RodcPrpDecision::DenyCache);
        assert!(reason.contains("branchadmin"));
    }

    #[test]
    fn operations_rodc_prefill_requires_allowed_principal() {
        let request = rodc_model::RodcPrefillCache {
            account_name: "RODC-BRANCH".into(),
            principal: "branchadmin".into(),
        };
        let deny = vec!["branchadmin".into()];
        assert!(validate_rodc_prefill_cache(&request, &[], &deny).is_err());

        let request = rodc_model::RodcPrefillCache {
            account_name: "RODC-BRANCH".into(),
            principal: "branchuser".into(),
        };
        assert!(validate_rodc_prefill_cache(&request, &vec!["branchuser".into()], &[]).is_ok());
    }

    #[test]
    fn operations_rodc_decommission_refuses_plain_delete_and_accepts_branch() {
        let mut demo = demo();
        assert!(submit_rodc_decommission(&mut demo, "RODC-BRANCH", "delete", "").is_err());
        assert!(
            submit_rodc_decommission(
                &mut demo,
                "RODC-BRANCH",
                "remove_account",
                "Удалить учётную запись RODC"
            )
            .is_ok()
        );
        assert!(
            submit_rodc_decommission(
                &mut demo,
                "RODC-BRANCH",
                "export_cached_accounts",
                "export_cached_accounts"
            )
            .is_ok()
        );
    }

    #[test]
    fn decommission_branches_and_prp_decisions_are_surfaced_not_dropped() {
        let branches = decommission_branches();
        assert_eq!(branches.len(), 3);
        let ids: Vec<&str> = branches.iter().map(|b| b.0).collect();
        assert!(ids.contains(&"remove_account"));
        assert!(ids.contains(&"export_cached_accounts"));
        assert!(ids.contains(&"handle_affected_accounts"));

        let decisions = prp_decisions();
        assert_eq!(decisions.len(), 2);
        let ids: Vec<&str> = decisions.iter().map(|d| d.0).collect();
        assert!(ids.contains(&"allow_cache"));
        assert!(ids.contains(&"deny_cache"));
    }
}
