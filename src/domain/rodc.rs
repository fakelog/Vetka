#![allow(dead_code)]
//! RODC model and validation for Vetka M6 (implementer B).
//!
//! Pure, provider-independent model for the Read-Only Domain Controller
//! administration surface. Refuses plain-delete semantics for RODC
//! decommission (the wizard has explicit branches — never a silent plain
//! delete), surfaces every PRP (Password Replication Policy) decision with a
//! reason, and keeps pre-create / pre-fill inputs validated before they reach
//! a provider. Forest-wide RODC concerns that are not in this milestone are
//! surfaced, never silently dropped.

/// Canonical RODC operation identifiers the decommission wizard offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RodcDecommissionBranch {
    /// Remove the RODC computer account itself (wizard branch, not plain delete).
    RemoveAccount,
    /// Export the list of accounts whose credentials are cached on this RODC.
    ExportCachedAccounts,
    /// Explicitly selected measure for the affected accounts the wizard surfaces.
    HandleAffectedAccounts,
}

impl RodcDecommissionBranch {
    /// Canonical id used by the `submit_rodc_decommission` port.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RemoveAccount => "remove_account",
            Self::ExportCachedAccounts => "export_cached_accounts",
            Self::HandleAffectedAccounts => "handle_affected_accounts",
        }
    }

    /// Human-readable branch name the confirm text must match.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::RemoveAccount => "Удалить учётную запись RODC",
            Self::ExportCachedAccounts => "Экспортировать кэшированные учётные записи",
            Self::HandleAffectedAccounts => "Обработать затронутые учётные записи",
        }
    }

    pub fn all() -> Vec<Self> {
        vec![
            Self::RemoveAccount,
            Self::ExportCachedAccounts,
            Self::HandleAffectedAccounts,
        ]
    }

    /// Accepts the canonical id or the display name, case-insensitive, trimmed.
    pub fn parse(name: &str) -> Option<Self> {
        let name = name.trim().to_lowercase();
        Self::all().into_iter().find(|branch| {
            name == branch.as_str().to_lowercase() || name == branch.display_name().to_lowercase()
        })
    }
}

/// RODC pre-create request, validated before it reaches the provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RodcPrecreate {
    pub account_name: String,
    pub site: String,
    pub delegated_admin: String,
    pub read_only: bool,
}

/// Password Replication Policy decision for one principal on one RODC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RodcPrpDecision {
    /// The principal is allowed to cache credentials on this RODC.
    AllowCache,
    /// The principal is denied — credentials are never cached.
    DenyCache,
}

impl RodcPrpDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AllowCache => "allow_cache",
            Self::DenyCache => "deny_cache",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::AllowCache => "Разрешить кэширование",
            Self::DenyCache => "Запретить кэширование",
        }
    }
}

/// Validate an RODC pre-create request before it reaches the provider.
///
/// The RODC account name must be non-empty and must not collide with an
/// existing DC name; the site and delegated admin must be non-empty; the
/// request is read-only by default. Every refusal names the offending field so
/// the caller can surface it instead of dropping the request.
pub fn validate_rodc_precreate(
    request: &RodcPrecreate,
    existing_dc_names: &[String],
) -> Result<(), String> {
    let account_name = request.account_name.trim();
    if account_name.is_empty() {
        return Err("Имя учётной записи RODC не задано. Предсоздание не выполнено.".into());
    }
    if account_name.to_lowercase().contains(" ") {
        return Err("Имя учётной записи RODC содержит пробел. Предсоздание не выполнено.".into());
    }
    let site = request.site.trim();
    if site.is_empty() {
        return Err("Сайт RODC не задан. Предсоздание не выполнено.".into());
    }
    let delegated_admin = request.delegated_admin.trim();
    if delegated_admin.is_empty() {
        return Err(
            "Делегированный администратор RODC не задан. Предсоздание не выполнено.".into(),
        );
    }
    if existing_dc_names
        .iter()
        .any(|dc| dc.trim().to_lowercase() == account_name.to_lowercase())
    {
        return Err(format!(
            "Учётная запись «{account_name}» уже существует среди контроллеров домена. Предсоздание не выполнено."
        ));
    }
    if !request.read_only {
        return Err(
            "Предсоздание доступно только для read-only контроллера домена. Предсоздание не выполнено."
                .into(),
        );
    }
    Ok(())
}

/// Resolve the PRP decision for a principal on an RODC.
///
/// Deny always wins over allow (a denied principal is never cached, even if
/// also allow-listed). The returned reason is surfaced to the user — never
/// silently dropped. `cached` and `authenticated` are the RODC's observed
/// lists (identifiers only, never secrets).
pub fn resolve_rodc_prp(
    principal: &str,
    allow_cache: &[String],
    deny_cache: &[String],
    cached: &[String],
    authenticated: &[String],
) -> (RodcPrpDecision, String) {
    let principal = principal.trim();
    if principal.is_empty() {
        return (
            RodcPrpDecision::DenyCache,
            "Субъект не задан. Кэширование запрещено.".into(),
        );
    }
    let is_denied = deny_cache
        .iter()
        .any(|d| d.trim().eq_ignore_ascii_case(principal));
    if is_denied {
        return (
            RodcPrpDecision::DenyCache,
            format!("Субъект «{principal}» в списке запрета кэширования. Кэширование запрещено."),
        );
    }
    let is_allowed = allow_cache
        .iter()
        .any(|a| a.trim().eq_ignore_ascii_case(principal));
    if is_allowed {
        return (
            RodcPrpDecision::AllowCache,
            format!(
                "Субъект «{principal}» в списке разрешения кэширования. Кэширование разрешено."
            ),
        );
    }
    let is_cached = cached
        .iter()
        .any(|c| c.trim().eq_ignore_ascii_case(principal));
    if is_cached {
        return (
            RodcPrpDecision::AllowCache,
            format!("Субъект «{principal}» уже в списке кэшированных учётных записей RODC."),
        );
    }
    let is_authenticated = authenticated
        .iter()
        .any(|a| a.trim().eq_ignore_ascii_case(principal));
    if is_authenticated {
        return (
            RodcPrpDecision::DenyCache,
            format!(
                "Субъект «{principal}» проходил аутентификацию через RODC, но не входит в политику разрешения. Кэширование запрещено."
            ),
        );
    }
    (
        RodcPrpDecision::DenyCache,
        format!(
            "Субъект «{principal}» не входит в политику репликации паролей RODC. Кэширование запрещено."
        ),
    )
}

/// Validate a decommission request for an RODC.
///
/// A plain delete is refused: the decommission wizard requires an explicit
/// branch (`RodcDecommissionBranch`) whose confirm text names the branch.
/// The returned refusal always names the branch/account so it is surfaced,
/// never silently dropped.
pub fn validate_rodc_decommission(
    account_name: &str,
    branch: &str,
    confirm: &str,
) -> Result<RodcDecommissionBranch, String> {
    let account_name = account_name.trim();
    if account_name.is_empty() {
        return Err("Учётная запись RODC не задана. Вывод из эксплуатации отменён.".into());
    }
    let parsed = match RodcDecommissionBranch::parse(branch) {
        Some(parsed) => parsed,
        None => {
            return Err(format!(
                "Неизвестная ветвь вывода RODC из эксплуатации «{branch}». Вывод из эксплуатации отменён."
            ));
        }
    };
    if confirm.trim().is_empty() {
        return Err(format!(
            "Подтверждение должно называть целевую ветвь «{}». Вывод из эксплуатации отменён.",
            parsed.display_name()
        ));
    }
    if !confirm.trim().eq_ignore_ascii_case(parsed.display_name())
        && !confirm.trim().eq_ignore_ascii_case(parsed.as_str())
    {
        return Err(format!(
            "Подтверждение должно называть целевую ветвь «{}». Вывод из эксплуатации отменён.",
            parsed.display_name()
        ));
    }
    Ok(parsed)
}

/// The RODC pre-fill cache request, validated before it reaches the provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RodcPrefillCache {
    pub account_name: String,
    pub principal: String,
}

/// Validate a pre-fill cache request for an RODC.
///
/// Both the RODC account and the target principal must be non-empty, and the
/// principal must be allow-listed (deny wins). The refusal names the
/// principal and account so it is surfaced.
pub fn validate_rodc_prefill_cache(
    request: &RodcPrefillCache,
    allow_cache: &[String],
    deny_cache: &[String],
) -> Result<(), String> {
    let account_name = request.account_name.trim();
    if account_name.is_empty() {
        return Err(
            "Учётная запись RODC не задана. Предварительное заполнение кэша отменено.".into(),
        );
    }
    let principal = request.principal.trim();
    if principal.is_empty() {
        return Err("Субъект не задан. Предварительное заполнение кэша отменено.".into());
    }
    let (decision, reason) = resolve_rodc_prp(principal, allow_cache, deny_cache, &[], &[]);
    if decision == RodcPrpDecision::DenyCache {
        return Err(format!(
            "Субъект «{principal}» не разрешён для кэширования на RODC «{account_name}»: {reason}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dc_names() -> Vec<String> {
        vec!["DC1.vetka.example".into(), "DC2.vetka.example".into()]
    }

    #[test]
    fn rodc_precreate_accepts_valid_request() {
        let request = RodcPrecreate {
            account_name: "RODC-BRANCH.vetka.example".into(),
            site: "BranchSite".into(),
            delegated_admin: "VETKA\\branchadmin".into(),
            read_only: true,
        };
        assert_eq!(validate_rodc_precreate(&request, &dc_names()), Ok(()));
    }

    #[test]
    fn rodc_precreate_refuses_empty_account_site_or_admin_naming_the_field() {
        let base = RodcPrecreate {
            account_name: "RODC-BRANCH.vetka.example".into(),
            site: "BranchSite".into(),
            delegated_admin: "VETKA\\branchadmin".into(),
            read_only: true,
        };
        let err = validate_rodc_precreate(
            &RodcPrecreate {
                account_name: "".into(),
                ..base.clone()
            },
            &dc_names(),
        )
        .unwrap_err();
        assert!(
            err.contains("учётной записи RODC"),
            "refusal must name the field: {err}"
        );

        let err = validate_rodc_precreate(
            &RodcPrecreate {
                site: "".into(),
                ..base.clone()
            },
            &dc_names(),
        )
        .unwrap_err();
        assert!(
            err.contains("Сайт RODC"),
            "refusal must name the site field: {err}"
        );

        let err = validate_rodc_precreate(
            &RodcPrecreate {
                delegated_admin: "".into(),
                ..base.clone()
            },
            &dc_names(),
        )
        .unwrap_err();
        assert!(
            err.contains("Делегированный администратор"),
            "refusal must name the admin field: {err}"
        );
    }

    #[test]
    fn rodc_precreate_refuses_existing_dc_name_and_non_readonly() {
        let request = RodcPrecreate {
            account_name: "DC1.vetka.example".into(),
            site: "BranchSite".into(),
            delegated_admin: "VETKA\\branchadmin".into(),
            read_only: true,
        };
        let err = validate_rodc_precreate(&request, &dc_names()).unwrap_err();
        assert!(
            err.contains("DC1.vetka.example"),
            "refusal must name the account: {err}"
        );
        assert!(err.contains("уже существует"), "{err}");

        let request = RodcPrecreate {
            account_name: "RODC-BRANCH.vetka.example".into(),
            site: "BranchSite".into(),
            delegated_admin: "VETKA\\branchadmin".into(),
            read_only: false,
        };
        let err = validate_rodc_precreate(&request, &dc_names()).unwrap_err();
        assert!(err.contains("read-only"), "{err}");
    }

    #[test]
    fn prp_deny_wins_over_allow_and_cached_authenticated_are_surfaced() {
        let allow = vec!["branchuser".into()];
        let deny = vec!["branchadmin".into()];
        let cached = vec!["cacheduser".into()];
        let authenticated = vec!["authuser".into()];

        let (decision, reason) =
            resolve_rodc_prp("branchadmin", &allow, &deny, &cached, &authenticated);
        assert_eq!(decision, RodcPrpDecision::DenyCache);
        assert!(reason.contains("branchadmin"));
        assert!(reason.contains("запрета"));

        let (decision, reason) =
            resolve_rodc_prp("branchuser", &allow, &deny, &cached, &authenticated);
        assert_eq!(decision, RodcPrpDecision::AllowCache);
        assert!(reason.contains("branchuser"));
        assert!(reason.contains("разрешения"));

        let (decision, reason) =
            resolve_rodc_prp("cacheduser", &allow, &deny, &cached, &authenticated);
        assert_eq!(decision, RodcPrpDecision::AllowCache);
        assert!(reason.contains("кэшированных"));

        let (decision, reason) =
            resolve_rodc_prp("authuser", &allow, &deny, &cached, &authenticated);
        assert_eq!(decision, RodcPrpDecision::DenyCache);
        assert!(reason.contains("аутентификацию"));
    }

    #[test]
    fn prp_refuses_empty_principal_with_surfaced_reason() {
        let (decision, reason) = resolve_rodc_prp("", &[], &[], &[], &[]);
        assert_eq!(decision, RodcPrpDecision::DenyCache);
        assert!(reason.contains("Субъект не задан"));
    }

    #[test]
    fn rodc_decommission_refuses_plain_delete_and_unknown_branch() {
        let err = validate_rodc_decommission("RODC-BRANCH", "", "").unwrap_err();
        assert!(
            err.contains("ветвь"),
            "plain delete must be refused as an unknown branch: {err}"
        );

        let err =
            validate_rodc_decommission("RODC-BRANCH", "delete", "Удалить учётную запись RODC")
                .unwrap_err();
        assert!(err.contains("Неизвестная ветвь"), "{err}");
    }

    #[test]
    fn rodc_decommission_accepts_confirm_naming_the_branch() {
        assert_eq!(
            validate_rodc_decommission(
                "RODC-BRANCH",
                "remove_account",
                "Удалить учётную запись RODC"
            ),
            Ok(RodcDecommissionBranch::RemoveAccount)
        );
        assert_eq!(
            validate_rodc_decommission(
                "RODC-BRANCH",
                "export_cached_accounts",
                "export_cached_accounts"
            ),
            Ok(RodcDecommissionBranch::ExportCachedAccounts)
        );
        assert_eq!(
            validate_rodc_decommission(
                "RODC-BRANCH",
                "handle_affected_accounts",
                "handle_affected_accounts"
            ),
            Ok(RodcDecommissionBranch::HandleAffectedAccounts)
        );
    }

    #[test]
    fn rodc_decommission_refuses_empty_account_and_empty_confirm() {
        let err = validate_rodc_decommission("", "remove_account", "Удалить учётную запись RODC")
            .unwrap_err();
        assert!(err.contains("Учётная запись RODC не задана"), "{err}");

        let err = validate_rodc_decommission("RODC-BRANCH", "remove_account", "").unwrap_err();
        assert!(err.contains("Подтверждение должно называть"), "{err}");
    }

    #[test]
    fn prefill_cache_requires_allowed_principal_and_names_account() {
        let request = RodcPrefillCache {
            account_name: "RODC-BRANCH".into(),
            principal: "branchuser".into(),
        };
        let allow = vec!["branchuser".into()];
        assert_eq!(validate_rodc_prefill_cache(&request, &allow, &[]), Ok(()));

        let request = RodcPrefillCache {
            account_name: "RODC-BRANCH".into(),
            principal: "branchadmin".into(),
        };
        let deny = vec!["branchadmin".into()];
        let err = validate_rodc_prefill_cache(&request, &allow, &deny).unwrap_err();
        assert!(err.contains("RODC-BRANCH"), "{err}");
        assert!(err.contains("branchadmin"), "{err}");
    }

    #[test]
    fn decommission_branch_parse_accepts_canonical_ids_and_display_names() {
        assert_eq!(
            RodcDecommissionBranch::parse("remove_account"),
            Some(RodcDecommissionBranch::RemoveAccount)
        );
        assert_eq!(
            RodcDecommissionBranch::parse("  Удалить учётную запись RODC  "),
            Some(RodcDecommissionBranch::RemoveAccount)
        );
        assert_eq!(RodcDecommissionBranch::parse("no_such_branch"), None);
    }

    #[test]
    fn decommission_branches_are_all_surfaced_not_dropped() {
        let all: Vec<RodcDecommissionBranch> = RodcDecommissionBranch::all().into_iter().collect();
        assert_eq!(all.len(), 3);
        assert!(all.contains(&RodcDecommissionBranch::RemoveAccount));
        assert!(all.contains(&RodcDecommissionBranch::ExportCachedAccounts));
        assert!(all.contains(&RodcDecommissionBranch::HandleAffectedAccounts));
    }
}
