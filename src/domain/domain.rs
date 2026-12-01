#![allow(dead_code)]
//! Domain/DFL/FFL page model and FSMO role taxonomy (M6, implementer A).
//!
//! The domain properties page (`ui/properties/domain.rs`) renders from this
//! model. Forest roles (Schema / Domain-Naming masters) are surfaced with an
//! explicit "not in this milestone" marker — they are listed, never silently
//! dropped. The transfer validator refuses them with a reason that names the
//! role, so a refused forest role is visible instead of disappearing.

/// Canonical FSMO role identifiers accepted by the transfer port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FsmoRole {
    #[allow(dead_code)]
    /// Хозяин относительных идентификаторов (RID Master).
    RidMaster,
    /// Эмулятор PDC (PDC Emulator).
    PdcEmulator,
    /// Хозяин инфраструктуры (Infrastructure Master).
    InfrastructureMaster,
    /// Лесная роль хозяина схемы (Schema Master) — не в этом выпуске.
    SchemaMaster,
    /// Лесная роль хозяина именования доменов (Domain Naming Master) — не в этом выпуске.
    DomainNamingMaster,
}

impl FsmoRole {
    /// Canonical id used by the `transfer_fsmo_role` port.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RidMaster => "rid_master",
            Self::PdcEmulator => "pdc_emulator",
            Self::InfrastructureMaster => "infrastructure_master",
            Self::SchemaMaster => "schema_master",
            Self::DomainNamingMaster => "domain_naming_master",
        }
    }

    /// Human-readable role name the confirm text must match.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::RidMaster => "RID Master",
            Self::PdcEmulator => "PDC Emulator",
            Self::InfrastructureMaster => "Infrastructure Master",
            Self::SchemaMaster => "Schema Master",
            Self::DomainNamingMaster => "Domain Naming Master",
        }
    }

    pub fn is_domain_role(self) -> bool {
        matches!(
            self,
            Self::RidMaster | Self::PdcEmulator | Self::InfrastructureMaster
        )
    }

    pub fn is_forest_role(self) -> bool {
        !self.is_domain_role()
    }

    pub fn all_domain() -> [Self; 3] {
        [
            Self::RidMaster,
            Self::PdcEmulator,
            Self::InfrastructureMaster,
        ]
    }

    pub fn all_forest() -> [Self; 2] {
        [Self::SchemaMaster, Self::DomainNamingMaster]
    }

    pub fn all() -> Vec<Self> {
        Self::all_domain()
            .into_iter()
            .chain(Self::all_forest())
            .collect()
    }

    pub fn all_for_display() -> Vec<(&'static str, &'static str)> {
        Self::all()
            .into_iter()
            .map(|role| (role.as_str(), role.display_name()))
            .collect()
    }

    /// Accepts the canonical id ("rid_master") or the display name
    /// ("RID Master"), case-insensitive, trimmed.
    pub fn parse(name: &str) -> Option<Self> {
        let name = name.trim().to_lowercase();
        Self::all_domain()
            .into_iter()
            .chain(Self::all_forest())
            .find(|role| {
                name == role.as_str().to_lowercase() || name == role.display_name().to_lowercase()
            })
    }
}

/// Validate an FSMO transfer before it reaches the provider.
///
/// Returns `(role_id, display_name)` on success. Every refusal names the
/// role it is about (surfaced to the user, never silently dropped). Forest
/// roles are refused because they are not in this milestone.
pub fn validate_fsmo_transfer(
    role_name: &str,
    confirm: &str,
) -> Result<(&'static str, &'static str), String> {
    let role = match FsmoRole::parse(role_name) {
        Some(role) => role,
        None => {
            return Err(format!(
                "Неизвестная роль FSMO «{role_name}». Роль не передана."
            ));
        }
    };

    if role.is_forest_role() {
        return Err(format!(
            "Роль «{}» не передаётся в этом выпуске (M7+): лесные роли «Schema Master» и «Domain Naming Master» не входят в M6. Роль не передана.",
            role.display_name()
        ));
    }

    let confirm = confirm.trim();
    if !confirm.eq_ignore_ascii_case(role.display_name())
        && !confirm.eq_ignore_ascii_case(role.as_str())
        && !confirm.eq_ignore_ascii_case(&role.display_name().to_lowercase())
    {
        return Err(format!(
            "Подтверждение должно называть целевую роль «{}» (введите «{}»). Роль не передана.",
            role.display_name(),
            role.display_name()
        ));
    }

    Ok((role.as_str(), role.display_name()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fsmo_role_parse_accepts_canonical_ids_and_display_names() {
        assert_eq!(FsmoRole::parse("rid_master"), Some(FsmoRole::RidMaster));
        assert_eq!(FsmoRole::parse("  RID Master  "), Some(FsmoRole::RidMaster));
        assert_eq!(FsmoRole::parse("pdc-emulator"), None);
        assert_eq!(
            FsmoRole::parse("schema_master"),
            Some(FsmoRole::SchemaMaster)
        );
    }

    #[test]
    fn domain_roles_are_exactly_the_three_domain_roles() {
        let domain: Vec<FsmoRole> = FsmoRole::all_domain().into_iter().collect();
        assert_eq!(domain.len(), 3);
        assert!(domain.contains(&FsmoRole::RidMaster));
        assert!(domain.contains(&FsmoRole::PdcEmulator));
        assert!(domain.contains(&FsmoRole::InfrastructureMaster));
        assert!(domain.into_iter().all(FsmoRole::is_domain_role));
    }

    #[test]
    fn forest_roles_are_surfaced_not_dropped_and_not_in_milestone() {
        let forest: Vec<FsmoRole> = FsmoRole::all_forest().into_iter().collect();
        assert_eq!(forest.len(), 2);
        assert!(forest.contains(&FsmoRole::SchemaMaster));
        assert!(forest.contains(&FsmoRole::DomainNamingMaster));
        assert!(forest.into_iter().all(FsmoRole::is_forest_role));
    }

    #[test]
    fn fsmo_transfer_accepts_confirm_naming_the_target_role() {
        assert_eq!(
            validate_fsmo_transfer("rid_master", "RID Master"),
            Ok(("rid_master", "RID Master"))
        );
        assert_eq!(
            validate_fsmo_transfer("PDC Emulator", "pdc_emulator"),
            Ok(("pdc_emulator", "PDC Emulator"))
        );
        assert_eq!(
            validate_fsmo_transfer("infrastructure_master", "Infrastructure Master"),
            Ok(("infrastructure_master", "Infrastructure Master"))
        );
    }

    #[test]
    fn fsmo_transfer_refuses_confirm_that_does_not_name_the_role() {
        let err = validate_fsmo_transfer("rid_master", "").unwrap_err();
        assert!(
            err.contains("RID Master"),
            "refusal must name the target role: {err}"
        );
        let err = validate_fsmo_transfer("pdc_emulator", "DC2.vetka.example").unwrap_err();
        assert!(
            err.contains("PDC Emulator"),
            "refusal must name the target role: {err}"
        );
        let err = validate_fsmo_transfer("infrastructure_master", "infra").unwrap_err();
        assert!(
            err.contains("Infrastructure Master"),
            "refusal must name the target role: {err}"
        );
    }

    #[test]
    fn fsmo_transfer_refuses_forest_roles_with_surfaced_reason_naming_the_role() {
        let err = validate_fsmo_transfer("schema_master", "Schema Master").unwrap_err();
        assert!(
            err.contains("Schema Master"),
            "refusal must name the role: {err}"
        );
        assert!(
            err.contains("M7+") || err.contains("не в этом выпуске"),
            "refusal must state not-in-this-milestone: {err}"
        );
        let err =
            validate_fsmo_transfer("domain_naming_master", "Domain Naming Master").unwrap_err();
        assert!(
            err.contains("Domain Naming Master"),
            "refusal must name the role: {err}"
        );
    }

    #[test]
    fn fsmo_transfer_refuses_unknown_roles_instead_of_dropping_them() {
        let err = validate_fsmo_transfer("schema", "Schema Master").unwrap_err();
        assert!(err.contains("Неизвестная роль FSMO"), "{err}");
        let err = validate_fsmo_transfer("", "").unwrap_err();
        assert!(err.contains("Неизвестная роль FSMO"), "{err}");
    }
}
