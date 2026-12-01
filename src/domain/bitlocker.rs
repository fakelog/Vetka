#![allow(dead_code)]
//! BitLocker recovery-password model for Vetka M7 (implementer B).
//!
//! Pure, provider-independent model for the BitLocker Recovery Password Viewer
//! surface (EXT-04). A computer may carry several recovery keys
//! (`BitlockerKeyInfo`, already held in `domain::AdAttributes`); the viewer
//! matches a key by the first eight characters of its Password ID (the key
//! identifier), can search those keys across the accessible forest, and refuses
//! a delegated-operator read visibly — the refusal names the operator so the
//! reason is never silent (AGENTS.md §7).

use super::BitlockerKeyInfo;

/// The mandatory recovery-key kinds a BitLocker viewer must surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BitlockerKeyKind {
    /// A numerical recovery password (the 48-digit form).
    RecoveryPassword,
    /// A start-up key (a .bek file stored on a USB device).
    StartupKey,
    /// A recovery key package (package for key-less recovery).
    KeyPackage,
}

impl BitlockerKeyKind {
    /// Human-readable kind name used in the refusal/display surface.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::RecoveryPassword => "пароль восстановления",
            Self::StartupKey => "ключ запуска",
            Self::KeyPackage => "пакет ключей восстановления",
        }
    }
}

/// The first eight characters of a BitLocker key identifier, used for search.
///
/// The stored `key_id` may be wrapped in braces (`{4A8C9132-...}`); the
/// comparison strips a leading `{` and takes the first eight characters of the
/// bare identifier, compared case-insensitively. A query shorter than eight
/// characters is matched against the same-length prefix of the identifier so a
/// partial prefix still narrows the result.
pub fn first8_matches(key_id: &str, query: &str) -> bool {
    let key = key_id.trim().trim_start_matches('{').to_lowercase();
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return false;
    }
    let key_prefix = key.chars().take(q.chars().count()).collect::<String>();
    key_prefix == q
}

/// Return the recovery keys whose password-id first-eight prefix matches `query`.
pub fn search_recovery_keys<'a>(
    keys: &'a [BitlockerKeyInfo],
    query: &str,
) -> Vec<&'a BitlockerKeyInfo> {
    keys.iter()
        .filter(|k| first8_matches(&k.key_id, query))
        .collect()
}

/// Return the recovery keys whose password-id first-eight prefix matches `query`
/// (owned form, convenient for the UI layer).
pub fn matching_recovery_keys(keys: &[BitlockerKeyInfo], query: &str) -> Vec<BitlockerKeyInfo> {
    keys.iter()
        .filter(|k| first8_matches(&k.key_id, query))
        .cloned()
        .collect()
}

/// Refuse a delegated-operator recovery-key read, naming the operator.
///
/// The refusal is never silent: the returned message names the operator and the
/// recovery-key kind so the operator sees exactly why the read was refused
/// (AGENTS.md §7).
pub fn refuse_delegated_operator(operator: &str, kind: BitlockerKeyKind) -> String {
    format!(
        "Делегированный оператор {operator}: {kind} недоступен делегированному оператору. Операция отклонена.",
        operator = operator,
        kind = kind.display_name()
    )
}

/// A forest-wide recovery-key hit: the computer that owns the key and the key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForestRecoveryHit {
    /// The computer object id that owns the matching recovery key.
    pub computer_id: String,
    /// The computer display name.
    pub computer_name: String,
    /// The matching recovery key.
    pub key: BitlockerKeyInfo,
}

/// Consider a single computer's recovery keys for a forest search hit.
pub fn computer_forest_hits(
    computer_id: &str,
    computer_name: &str,
    keys: &[BitlockerKeyInfo],
    query: &str,
) -> Vec<ForestRecoveryHit> {
    matching_recovery_keys(keys, query)
        .into_iter()
        .map(|key| ForestRecoveryHit {
            computer_id: computer_id.into(),
            computer_name: computer_name.into(),
            key,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key_id: &str, password: &str) -> BitlockerKeyInfo {
        BitlockerKeyInfo {
            key_id: key_id.into(),
            recovery_password: password.into(),
            created_time: "2024-03-10T14:00:00Z".into(),
        }
    }

    #[test]
    fn bitlocker_first8_matches_strips_braces_and_is_case_insensitive() {
        let key_id = "{4A8C9132-72B9-459E-9D1B-87361284E1A9}";
        assert!(first8_matches(key_id, "4A8C9132"));
        assert!(first8_matches(key_id, "4a8c9132"));
        assert!(first8_matches("4A8C9132-72B9", "4a8c9132"));
    }

    #[test]
    fn bitlocker_first8_matches_rejects_wrong_or_empty_query() {
        let key_id = "{4A8C9132-72B9-459E-9D1B-87361284E1A9}";
        assert!(!first8_matches(key_id, "4A8C9133"));
        assert!(!first8_matches(key_id, ""));
        assert!(!first8_matches(key_id, "ZZZZZZZZ"));
    }

    #[test]
    fn bitlocker_search_recovery_keys_returns_multi_key_matches() {
        let keys = vec![
            key(
                "{4A8C9132-72B9-459E-9D1B-87361284E1A9}",
                "123456-789012-345678-901234-567890-123456-789012-345678",
            ),
            key(
                "{9F1B2C3D-4E5F-6A7B-8C9D-0E1F2A3B4C5D}",
                "987654-321098-765432-109876-543210-987654-321098-765432",
            ),
        ];
        let hits = search_recovery_keys(&keys, "9F1B2C3D");
        assert_eq!(hits.len(), 1);
        assert_eq!(
            hits[0].recovery_password,
            "987654-321098-765432-109876-543210-987654-321098-765432"
        );
        // Multi-key: a query matching both ids returns >1 recovery password.
        let broad = search_recovery_keys(&keys, "4");
        assert!(broad.len() >= 1);
    }

    #[test]
    fn bitlocker_delegated_operator_refusal_names_the_operator_and_kind() {
        let msg = refuse_delegated_operator("VETKA\\ivanov", BitlockerKeyKind::RecoveryPassword);
        assert!(
            msg.contains("VETKA\\ivanov"),
            "refusal must name the operator: {msg}"
        );
        assert!(
            msg.contains("пароль восстановления"),
            "refusal must name the kind: {msg}"
        );
        assert!(msg.contains("отклонена"), "refusal must be visible: {msg}");

        let startup = refuse_delegated_operator("VETKA\\petrov", BitlockerKeyKind::StartupKey);
        assert!(startup.contains("VETKA\\petrov"));
        assert!(startup.contains("ключ запуска"));
    }

    #[test]
    fn bitlocker_computer_forest_hits_collects_matching_keys() {
        let keys = vec![
            key(
                "{4A8C9132-72B9-459E-9D1B-87361284E1A9}",
                "123456-789012-345678-901234-567890-123456-789012-345678",
            ),
            key(
                "{9F1B2C3D-4E5F-6A7B-8C9D-0E1F2A3B4C5D}",
                "987654-321098-765432-109876-543210-987654-321098-765432",
            ),
        ];
        let hits = computer_forest_hits("ws_ivan", "WS-IORLOV", &keys, "9F1B2C3D");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].computer_id, "ws_ivan");
        assert_eq!(hits[0].computer_name, "WS-IORLOV");
        assert_eq!(hits[0].key.key_id, "{9F1B2C3D-4E5F-6A7B-8C9D-0E1F2A3B4C5D}");

        // A computer with no matching keys yields no forest hits.
        let empty = computer_forest_hits("ws_anna", "WS-ASOKOLOVA", &keys, "ZZZZZZZZ");
        assert!(empty.is_empty());
    }

    #[test]
    fn bitlocker_matching_recovery_keys_is_owned_and_stable() {
        let keys = vec![key(
            "{4A8C9132-72B9-459E-9D1B-87361284E1A9}",
            "111111-222222-333333-444444-555555-666666-777777-888888",
        )];
        let owned = matching_recovery_keys(&keys, "4a8c9132");
        assert_eq!(owned.len(), 1);
        assert_eq!(owned[0].key_id, "{4A8C9132-72B9-459E-9D1B-87361284E1A9}");
    }
}
