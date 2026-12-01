#![allow(dead_code)]
//! Localization catalog for Vetka M8 (release candidate).
//!
//! A small, tested message catalog keyed by locale and message id. Pure model
//! (no I/O). Lookups return the stored string or an explicit `None` (never a
//! silent empty fallback for a missing translation, so a gap is visible).

use std::collections::HashMap;

/// A supported locale code.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Locale {
    /// Russian (primary UI language).
    Ru,
    /// English.
    En,
}

impl Locale {
    /// All supported locales, stable order.
    pub fn all() -> Vec<Locale> {
        vec![Locale::Ru, Locale::En]
    }

    /// Locale code string.
    pub fn code(self) -> &'static str {
        match self {
            Locale::Ru => "ru",
            Locale::En => "en",
        }
    }
}

/// The localization catalog: message-id → {locale → text}.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocalizationCatalog {
    entries: HashMap<&'static str, HashMap<Locale, &'static str>>,
}

impl LocalizationCatalog {
    /// Build the built-in catalog (a representative set).
    pub fn builtin() -> Self {
        let mut c = LocalizationCatalog::default();
        c.set("laps.title", Locale::Ru, "Локальный пароль администратора");
        c.set("laps.title", Locale::En, "Local Administrator Password");
        c.set(
            "bitlocker.title",
            Locale::Ru,
            "Ключи восстановления BitLocker",
        );
        c.set("bitlocker.title", Locale::En, "BitLocker Recovery Keys");
        c.set("ext.title", Locale::Ru, "Расширения каталога");
        c.set("ext.title", Locale::En, "Directory extensions");
        c.set("a11y.focus_visible", Locale::Ru, "Видимый фокус");
        c.set("a11y.focus_visible", Locale::En, "Visible focus");
        c.set(
            "pilot.days_left",
            Locale::Ru,
            "Осталось рабочих дней пилота",
        );
        c.set("pilot.days_left", Locale::En, "Pilot working days left");
        c
    }

    fn set(&mut self, id: &'static str, locale: Locale, text: &'static str) {
        self.entries.entry(id).or_default().insert(locale, text);
    }

    /// Look up `id` in `locale`. Returns `None` (explicit gap) when missing,
    /// never a silent empty string.
    pub fn lookup(&self, id: &str, locale: Locale) -> Option<&'static str> {
        self.entries.get(id).and_then(|m| m.get(&locale).copied())
    }

    /// Number of catalog message ids.
    pub fn message_count(&self) -> usize {
        self.entries.len()
    }
}

/// Number of supported locales.
pub fn locale_count() -> usize {
    Locale::all().len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_lookup_returns_stored_string_per_locale() {
        let c = LocalizationCatalog::builtin();
        assert_eq!(
            c.lookup("laps.title", Locale::Ru),
            Some("Локальный пароль администратора")
        );
        assert_eq!(
            c.lookup("laps.title", Locale::En),
            Some("Local Administrator Password")
        );
    }

    #[test]
    fn builtin_lookup_missing_is_explicit_none() {
        let c = LocalizationCatalog::builtin();
        assert_eq!(c.lookup("no.such.message", Locale::Ru), None);
    }

    #[test]
    fn locale_count_is_two() {
        assert_eq!(locale_count(), 2);
        let c = LocalizationCatalog::builtin();
        assert!(c.message_count() >= 5);
    }
}
