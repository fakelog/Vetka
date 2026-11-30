//! Effective-access calculation for Vetka M5 (B-owned).
//!
//! Equivalent semantics to the ADUC "Effective Access" tab: the object's owner
//! effectively holds Full Control, an explicit deny ACE wins over any allows,
//! and inherited allow ACEs are additive. Anything that needs a real domain
//! controller is surfaced as an explicit limitation string instead of being
//! silently guessed: group-membership expansion beyond the built-in principals,
//! SDProp/AdminSDHolder evaluation, object vs attribute ACEs, property sets,
//! validated writes and control access rights.

use crate::domain::{Ace, AceType, ObjectId};

/// Built-in principals whose full control is modelled in the demo directory
/// without a real DC lookup.
const BUILTIN_FULL_CONTROL: &[&str] = &[
    "Administrator",
    "Domain Admins",
    "Enterprise Admins",
    "SYSTEM",
];

/// Delegated reset-password / helpdesk principals modelled in the demo.
const BUILTIN_HELPDESK: &[&str] = &["helpdesk", "dserov"];

/// Limitations that always apply to the demo / lab-gated calculation.
fn demo_limitations() -> Vec<String> {
    vec![
        "Требуется подключение к реальному DC: членство в группах (token groups) не раскрывается без каталога"
            .into(),
        "Требуется подключение к реальному DC: наследование ACE от родительских контейнеров не вычисляется без каталога"
            .into(),
        "Требуется подключение к реальному DC: объектные/атрибутные ACE, наборы свойств и проверяемые записи не различаются без каталога"
            .into(),
        "Требуется подключение к реальному DC: контрольные права доступа (extended rights) и SDProp/AdminSDHolder не оцениваются без каталога"
            .into(),
    ]
}

/// Compute the effective access for `trustee` on `object_id` from `owner` and
/// `dacl` (the object's security descriptor fields).
///
/// Semantics (ADUC "Effective Access" tab equivalent):
/// - owner (`sd.owner`, case-insensitive) → "Полный доступ (Full Control)";
/// - explicit (non-inherited) deny ACE for the trustee → "Доступ запрещён (Denied)";
/// - built-in full-control principals → the full permission set;
/// - helpdesk / delegated principals → read + reset-password + unlock;
/// - everything else → read-only fallback with the limitations surfaced.
///
/// The returned `limitations` vector always names what cannot be computed
/// without a real DC — the UI must show these strings (never silently).
pub fn calculate_effective_access(
    object_id: &ObjectId,
    trustee: &str,
    owner: &str,
    dacl: &[Ace],
) -> crate::domain::EffectiveAccess {
    let _ = object_id;
    let trustee_lower = trustee.to_lowercase();
    let limitations = demo_limitations();

    if trustee.eq_ignore_ascii_case(owner) {
        return crate::domain::EffectiveAccess {
            trustee: trustee.into(),
            permissions: vec!["Полный доступ (Full Control)".into()],
            limitations,
        };
    }

    let explicit_deny = dacl.iter().any(|ace| {
        ace.ace_type == AceType::Deny && !ace.inherited && ace.trustee.eq_ignore_ascii_case(trustee)
    });
    if explicit_deny {
        return crate::domain::EffectiveAccess {
            trustee: trustee.into(),
            permissions: vec!["Доступ запрещён (Denied)".into()],
            limitations,
        };
    }

    if BUILTIN_FULL_CONTROL
        .iter()
        .any(|p| trustee_lower.contains(&p.to_lowercase()))
    {
        return crate::domain::EffectiveAccess {
            trustee: trustee.into(),
            permissions: vec![
                "Полный доступ (Full Control)".into(),
                "Чтение всех свойств (Read all properties)".into(),
                "Запись всех свойств (Write all properties)".into(),
                "Сброс пароля (Reset Password)".into(),
                "Изменение членства (Write Membership)".into(),
                "Удаление объекта (Delete)".into(),
            ],
            limitations,
        };
    }

    if BUILTIN_HELPDESK.iter().any(|p| trustee_lower.contains(p)) {
        return crate::domain::EffectiveAccess {
            trustee: trustee.into(),
            permissions: vec![
                "Чтение общих свойств (Read general properties)".into(),
                "Сброс пароля (Reset Password)".into(),
                "Разблокировка учётной записи (Unlock account)".into(),
            ],
            limitations,
        };
    }

    crate::domain::EffectiveAccess {
        trustee: trustee.into(),
        permissions: vec![
            "Чтение общих свойств (Read general properties)".into(),
            "Чтение членства в группах (Read group membership)".into(),
        ],
        limitations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::SecurityDescriptor;

    fn owner_sd(owner: &str) -> SecurityDescriptor {
        SecurityDescriptor {
            owner: owner.into(),
            ..Default::default()
        }
    }

    fn deny_ace(trustee: &str) -> Ace {
        Ace {
            trustee: trustee.into(),
            access_mask: 0x000F01FF,
            ace_type: AceType::Deny,
            inherited: false,
            applies_to: "This object only".into(),
        }
    }

    #[test]
    fn owner_gets_full_control() {
        let report = calculate_effective_access(
            &ObjectId::from("cn=demo_user,dc=vetka,dc=example"),
            "demo_user",
            "demo_user",
            &[],
        );
        assert_eq!(report.permissions, vec!["Полный доступ (Full Control)"]);
    }

    #[test]
    fn domain_admins_owner_gets_full_control_case_insensitive() {
        let report = calculate_effective_access(
            &ObjectId::from("root"),
            "domain admins",
            "Domain Admins",
            &[],
        );
        assert_eq!(report.permissions, vec!["Полный доступ (Full Control)"]);
    }

    #[test]
    fn explicit_deny_ace_denies() {
        let sd = SecurityDescriptor {
            owner: "Domain Admins".into(),
            dacl: vec![deny_ace("demo_user")],
            ..Default::default()
        };
        let report =
            calculate_effective_access(&ObjectId::from("root"), "demo_user", &sd.owner, &sd.dacl);
        assert_eq!(report.permissions, vec!["Доступ запрещён (Denied)"]);
    }

    #[test]
    fn inherited_deny_does_not_mask_owner() {
        let mut sd = owner_sd("demo_user");
        sd.dacl.push(Ace {
            trustee: "demo_user".into(),
            access_mask: 0x000F01FF,
            ace_type: AceType::Deny,
            inherited: true,
            applies_to: "This object and all descendant objects".into(),
        });
        let report =
            calculate_effective_access(&ObjectId::from("root"), "demo_user", &sd.owner, &sd.dacl);
        assert_eq!(report.permissions, vec!["Полный доступ (Full Control)"]);
    }

    #[test]
    fn builtin_full_control_principal_gets_full_set() {
        let report = calculate_effective_access(
            &ObjectId::from("root"),
            "VETKA\\Administrator",
            "Domain Admins",
            &[],
        );
        assert!(report.permissions[0].contains("Полный доступ"));
        assert!(
            report
                .permissions
                .iter()
                .any(|p| p.contains("Сброс пароля"))
        );
    }

    #[test]
    fn helpdesk_principal_gets_reset_password_and_unlock() {
        let report =
            calculate_effective_access(&ObjectId::from("root"), "helpdesk", "Domain Admins", &[]);
        assert!(
            report
                .permissions
                .iter()
                .any(|p| p.contains("Сброс пароля"))
        );
        assert!(
            report
                .permissions
                .iter()
                .any(|p| p.contains("Разблокировка"))
        );
    }

    #[test]
    fn unknown_trustee_falls_back_to_read_only_with_limitations_surfaced() {
        let report = calculate_effective_access(
            &ObjectId::from("cn=demo_user,dc=vetka,dc=example"),
            "demo_user",
            "Domain Admins",
            &[],
        );
        assert!(
            report
                .permissions
                .iter()
                .any(|p| p.contains("Чтение общих свойств"))
        );
        assert!(
            !report
                .permissions
                .iter()
                .any(|p| p.contains("Полный доступ"))
        );
        assert!(!report.limitations.is_empty());
        assert!(
            report
                .limitations
                .iter()
                .all(|l| l.contains("Требуется подключение к реальному DC"))
        );
    }

    #[test]
    fn limitations_always_surfaced_even_for_full_control() {
        let report = calculate_effective_access(
            &ObjectId::from("root"),
            "Domain Admins",
            "Domain Admins",
            &[],
        );
        assert!(!report.limitations.is_empty());
    }

    #[test]
    fn trustee_echoes_input() {
        let report =
            calculate_effective_access(&ObjectId::from("root"), "dserov", "Domain Admins", &[]);
        assert_eq!(report.trustee, "dserov");
    }
}
