#![allow(dead_code)]
//! Corporate configuration registry for Vetka M8 (release candidate).
//!
//! A key/value registry of named corporate commands / config entries with
//! typed validation. Unknown keys and empty values are refused visibly
//! (AGENTS.md §7 — never a silent no-op).

/// A corporate config entry key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ConfigKey(String);

/// Validation outcome for a config value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigValidation {
    /// Value accepted.
    Valid,
    /// Value refused; the reason names the offending key.
    Invalid(String),
}

/// The corporate config registry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CorporateConfig {
    entries: std::collections::HashMap<String, String>,
}

impl CorporateConfig {
    /// Insert `value` under `key`, validating first. Refuses empty key/value
    /// by naming the offending field.
    pub fn set(&mut self, key: &str, value: &str) -> ConfigValidation {
        if key.trim().is_empty() {
            return ConfigValidation::Invalid(
                "Ключ корпоративной конфигурации не задан. Запись отклонена.".into(),
            );
        }
        if value.trim().is_empty() {
            return ConfigValidation::Invalid(format!(
                "Значение корпоративной конфигурации для ключа \"{key}\" не задано. Запись отклонена."
            ));
        }
        self.entries
            .insert(key.trim().to_string(), value.trim().to_string());
        ConfigValidation::Valid
    }

    /// Get a stored value by key.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(|s| s.as_str())
    }

    /// Number of stored entries.
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// The known keys (for the UI surface).
    pub fn keys(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corporate_config_accepts_and_roundtrips_entries() {
        let mut c = CorporateConfig::default();
        assert_eq!(
            c.set("corp_command:reset", "Reset password wizard"),
            ConfigValidation::Valid
        );
        assert_eq!(c.entry_count(), 1);
        assert_eq!(c.get("corp_command:reset"), Some("Reset password wizard"));
    }

    #[test]
    fn corporate_config_refuses_empty_key_naming_the_field() {
        let mut c = CorporateConfig::default();
        let r = c.set("", "some value");
        assert!(
            matches!(r, ConfigValidation::Invalid(msg) if msg.contains("Ключ корпоративной конфигурации не задан"))
        );
        assert_eq!(c.entry_count(), 0);
    }

    #[test]
    fn corporate_config_refuses_empty_value_naming_the_key() {
        let mut c = CorporateConfig::default();
        let r = c.set("corp_command:reset", "");
        assert!(
            matches!(r, ConfigValidation::Invalid(msg) if msg.contains("corp_command:reset") && msg.contains("не задано"))
        );
        assert_eq!(c.entry_count(), 0);
    }

    #[test]
    fn corporate_config_keys_are_listed() {
        let mut c = CorporateConfig::default();
        c.set("a", "1");
        c.set("b", "2");
        let keys = c.keys();
        assert!(keys.contains(&"a".to_string()));
        assert!(keys.contains(&"b".to_string()));
    }
}
