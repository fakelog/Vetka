#![allow(dead_code)]
//! In-forest cross-domain move model for Vetka M6 (implementer C).
//!
//! Pure, provider-independent model for the in-forest cross-domain move
//! wizard surface. The move `type` is surfaced (never silently dropped); the
//! caller rights (delete on the source, create on the target) must be
//! confirmed; and for a cross-domain move the RID master of BOTH the source
//! and the target domain must be named — a cross-domain move without both RID
//! masters is refused with a reason that names the missing side. Intra-domain
//! reparenting needs no cross-domain RID coordination. Forest-wide move
//! concerns not in this milestone are surfaced, never silently dropped.

/// The kind of object move the wizard performs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    /// In-forest cross-domain move: the RID master of both domains must be confirmed.
    CrossDomain,
    /// Same-domain reparent: no cross-domain RID coordination is required.
    IntraDomain,
}

impl MoveKind {
    /// Canonical id used by the `submit_cross_domain_move` port.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CrossDomain => "cross_domain",
            Self::IntraDomain => "intra_domain",
        }
    }

    /// Human-readable move type the confirm text must match.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::CrossDomain => "Междоменное перемещение",
            Self::IntraDomain => "Перемещение внутри домена",
        }
    }

    /// True when this is the in-forest cross-domain move (RID master of both domains).
    pub fn is_cross_domain(self) -> bool {
        matches!(self, Self::CrossDomain)
    }

    /// Every move kind the wizard offers, all of them named.
    pub fn all() -> Vec<Self> {
        vec![Self::CrossDomain, Self::IntraDomain]
    }

    /// Accepts the canonical id ("cross_domain") or the display name, case-insensitive, trimmed.
    pub fn parse(name: &str) -> Option<Self> {
        let name = name.trim().to_lowercase();
        Self::all().into_iter().find(|kind| {
            name == kind.as_str().to_lowercase() || name == kind.display_name().to_lowercase()
        })
    }
}

/// Validate an in-forest cross-domain move before it reaches the provider.
///
/// Returns `(kind, display_name)` on success. Every refusal names the
/// offending item (move type, rights, or the missing RID master of the source
/// or target domain) so the caller can surface it instead of dropping the
/// request. A cross-domain move always requires the RID master of both
/// domains; an intra-domain reparent does not.
pub fn validate_cross_domain_move(
    move_type: &str,
    rights_confirmed: bool,
    source_rid_master: &str,
    target_rid_master: &str,
    confirm: &str,
) -> Result<(MoveKind, &'static str), String> {
    let kind = match MoveKind::parse(move_type) {
        Some(kind) => kind,
        None => {
            return Err(format!(
                "Неизвестный тип перемещения «{move_type}». Перемещение не выполнено."
            ));
        }
    };

    if !rights_confirmed {
        return Err(format!(
            "Права на перемещение не подтверждены (удаление на источнике, создание на цели). Перемещение «{}» не выполне��о.",
            kind.display_name()
        ));
    }

    if kind.is_cross_domain() {
        if source_rid_master.trim().is_empty() {
            return Err(format!(
                "RID-мастер исходного домена не назван. Междоменное перемещение «{}» не выполнено.",
                kind.display_name()
            ));
        }
        if target_rid_master.trim().is_empty() {
            return Err(format!(
                "RID-мастер целевого домена не назван. Междоменное перемещение «{}» не выполнено.",
                kind.display_name()
            ));
        }
        let confirm = confirm.trim();
        if confirm.is_empty()
            || (!confirm.eq_ignore_ascii_case(kind.display_name())
                && !confirm.eq_ignore_ascii_case(kind.as_str()))
        {
            return Err(format!(
                "Подтверждение должно называть тип перемещения «{}». Перемещение не выполнено.",
                kind.display_name()
            ));
        }
    } else if confirm.trim().is_empty() {
        return Err(format!(
            "Подтверждение не задано. Перемещение «{}» не выполнено.",
            kind.display_name()
        ));
    }

    Ok((kind, kind.display_name()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_kind_parse_accepts_canonical_ids_and_display_names() {
        assert_eq!(MoveKind::parse("cross_domain"), Some(MoveKind::CrossDomain));
        assert_eq!(
            MoveKind::parse("  Междоменное перемещение  "),
            Some(MoveKind::CrossDomain)
        );
        assert_eq!(MoveKind::parse("intra_domain"), Some(MoveKind::IntraDomain));
        assert_eq!(MoveKind::parse("no_such_move"), None);
        assert_eq!(MoveKind::parse(""), None);
    }

    #[test]
    fn move_kinds_are_all_surfaced_not_dropped() {
        let kinds: Vec<MoveKind> = MoveKind::all().into_iter().collect();
        assert_eq!(kinds.len(), 2);
        assert!(kinds.contains(&MoveKind::CrossDomain));
        assert!(kinds.contains(&MoveKind::IntraDomain));
        assert!(MoveKind::CrossDomain.is_cross_domain());
        assert!(!MoveKind::IntraDomain.is_cross_domain());
    }

    #[test]
    fn cross_domain_move_accepts_valid_request_with_both_rid_masters_named() {
        assert_eq!(
            validate_cross_domain_move(
                "cross_domain",
                true,
                "DC1.vetka.example",
                "DC2.vetka.example",
                "Междоменное перемещение"
            ),
            Ok((MoveKind::CrossDomain, "Междоменное перемещение"))
        );
        assert_eq!(
            validate_cross_domain_move(
                "cross_domain",
                true,
                "DC1.vetka.example",
                "DC2.vetka.example",
                "cross_domain"
            ),
            Ok((MoveKind::CrossDomain, "Междоменное перемещение"))
        );
        assert_eq!(
            validate_cross_domain_move("intra_domain", true, "", "", "Перемещение внутри домена"),
            Ok((MoveKind::IntraDomain, "Перемещение внутри домена"))
        );
    }

    #[test]
    fn cross_domain_move_refuses_unknown_type_naming_it() {
        let err = validate_cross_domain_move("schema_master", true, "DC1", "DC2", "").unwrap_err();
        assert!(
            err.contains("schema_master"),
            "refusal must name the move type: {err}"
        );
        let err = validate_cross_domain_move("", true, "DC1", "DC2", "").unwrap_err();
        assert!(err.contains("Неизвестный тип перемещения"), "{err}");
    }

    #[test]
    fn cross_domain_move_refuses_unconfirmed_rights_naming_the_type() {
        let err = validate_cross_domain_move(
            "cross_domain",
            false,
            "DC1.vetka.example",
            "DC2.vetka.example",
            "Междоменное перемещение",
        )
        .unwrap_err();
        assert!(
            err.contains("Междоменное перемещение"),
            "refusal must name the move type: {err}"
        );
        assert!(
            err.contains("Права на перемещение не подтверждены"),
            "{err}"
        );

        let err =
            validate_cross_domain_move("intra_domain", false, "", "", "Перемещение внутри домена")
                .unwrap_err();
        assert!(
            err.contains("Перемещение внутри домена"),
            "refusal must name the move type: {err}"
        );
    }

    #[test]
    fn cross_domain_move_refuses_missing_rid_master_of_either_domain() {
        let err = validate_cross_domain_move(
            "cross_domain",
            true,
            "",
            "DC2.vetka.example",
            "Междоменное перемещение",
        )
        .unwrap_err();
        assert!(
            err.contains("RID-мастер исходного домена не назван"),
            "{err}"
        );

        let err = validate_cross_domain_move(
            "cross_domain",
            true,
            "DC1.vetka.example",
            "",
            "Междоменное перемещение",
        )
        .unwrap_err();
        assert!(
            err.contains("RID-мастер целевого домена не назван"),
            "{err}"
        );
    }

    #[test]
    fn cross_domain_move_refuses_confirm_that_does_not_name_the_type() {
        let err = validate_cross_domain_move(
            "cross_domain",
            true,
            "DC1.vetka.example",
            "DC2.vetka.example",
            "",
        )
        .unwrap_err();
        assert!(
            err.contains("Междоменное перемещение"),
            "refusal must name the move type: {err}"
        );

        let err = validate_cross_domain_move(
            "cross_domain",
            true,
            "DC1.vetka.example",
            "DC2.vetka.example",
            "DC2.vetka.example",
        )
        .unwrap_err();
        assert!(err.contains("Подтверждение должно называть"), "{err}");
    }

    #[test]
    fn intra_domain_move_refuses_empty_confirm() {
        let err = validate_cross_domain_move("intra_domain", true, "", "", "").unwrap_err();
        assert!(
            err.contains("Перемещение внутри домена"),
            "refusal must name the move type: {err}"
        );
        assert!(err.contains("Подтверждение не задано"), "{err}");
    }
}

/// The kind of referral a directory returns.
///
/// Surfaced, never dropped: every referral the directory hands back is named
/// (`CrossDomain` / `Continuation` / `GlobalCatalog`) so the caller can show
/// it instead of discarding it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferralKind {
    /// A cross-domain referral to a naming context in another domain.
    CrossDomain,
    /// A continuation reference to another DC in the same domain.
    Continuation,
    /// A global-catalog referral to a GC server.
    GlobalCatalog,
}

impl ReferralKind {
    /// Canonical id used by the referral surface (e.g. `cross_domain`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CrossDomain => "cross_domain",
            Self::Continuation => "continuation",
            Self::GlobalCatalog => "global_catalog",
        }
    }

    /// Human-readable referral kind the confirm text must match.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::CrossDomain => "Междоменное перенаправление",
            Self::Continuation => "Продолжение внутри домена",
            Self::GlobalCatalog => "Перенаправление к глобальному каталогу",
        }
    }

    /// Every referral kind the surface offers — all of them named.
    pub fn all() -> Vec<Self> {
        vec![Self::CrossDomain, Self::Continuation, Self::GlobalCatalog]
    }

    /// How many referral kinds the surface carries (always 3).
    pub fn count() -> usize {
        Self::all().len()
    }

    /// Accepts the canonical id (`cross_domain`) or the display name,
    /// case-insensitive, trimmed. Unknown names return `None` (surfaced as
    /// "no such referral", never silently matched).
    pub fn parse(name: &str) -> Option<Self> {
        let name = name.trim().to_lowercase();
        Self::all().into_iter().find(|kind| {
            name == kind.as_str().to_lowercase() || name == kind.display_name().to_lowercase()
        })
    }
}

/// How many referral kinds the surface carries.
///
/// The count is a named constant (`3`): a dropped variant would change it,
/// so the demo constructor can assert `referral_kind_count() == 3`.
pub fn referral_kind_count() -> usize {
    ReferralKind::count()
}

/// A surfaced referral: the kind plus the target name, never dropped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Referral {
    /// The kind of referral (named, never dropped).
    pub kind: ReferralKind,
    /// The target the referral points at (e.g. `DC2.vetka.example`).
    pub name: String,
}

/// Surface a referral instead of dropping it.
///
/// Trims the target name; an empty name is still surfaced (visible, not
/// discarded) so the caller can report a nameless referral honestly.
pub fn surface_referral(kind: ReferralKind, name: &str) -> Referral {
    Referral {
        kind,
        name: name.trim().to_string(),
    }
}

#[cfg(test)]
mod referral_tests {
    use super::*;

    #[test]
    fn referral_kind_count_is_three() {
        assert_eq!(referral_kind_count(), 3);
        assert_eq!(ReferralKind::count(), 3);
    }

    #[test]
    fn referral_kinds_are_all_surfaced_not_dropped() {
        let kinds: Vec<ReferralKind> = ReferralKind::all().into_iter().collect();
        assert_eq!(kinds.len(), 3);
        assert!(kinds.contains(&ReferralKind::CrossDomain));
        assert!(kinds.contains(&ReferralKind::Continuation));
        assert!(kinds.contains(&ReferralKind::GlobalCatalog));
    }

    #[test]
    fn referral_kind_parse_accepts_canonical_ids_and_display_names() {
        assert_eq!(
            ReferralKind::parse("cross_domain"),
            Some(ReferralKind::CrossDomain)
        );
        assert_eq!(
            ReferralKind::parse("  Междоменное перенаправление  "),
            Some(ReferralKind::CrossDomain)
        );
        assert_eq!(
            ReferralKind::parse("continuation"),
            Some(ReferralKind::Continuation)
        );
        assert_eq!(
            ReferralKind::parse("global_catalog"),
            Some(ReferralKind::GlobalCatalog)
        );
        assert_eq!(ReferralKind::parse("no_such_referral"), None);
        assert_eq!(ReferralKind::parse(""), None);
    }

    #[test]
    fn surface_referral_keeps_kind_and_name() {
        let referral = surface_referral(ReferralKind::CrossDomain, "DC2.vetka.example");
        assert_eq!(referral.kind, ReferralKind::CrossDomain);
        assert_eq!(referral.name, "DC2.vetka.example");
        assert_eq!(referral.kind.as_str(), "cross_domain");
        assert_eq!(referral.kind.display_name(), "Междоменное перенаправление");
    }

    #[test]
    fn surface_referral_trims_name_and_surfaces_empty_name() {
        let referral = surface_referral(ReferralKind::Continuation, "  DC2.vetka.example  ");
        assert_eq!(referral.name, "DC2.vetka.example");
        let nameless = surface_referral(ReferralKind::GlobalCatalog, "");
        assert_eq!(nameless.name, "");
        assert_eq!(nameless.kind, ReferralKind::GlobalCatalog);
    }
}
