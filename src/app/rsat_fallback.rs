#![allow(dead_code)]
//! RSAT-fallback logger for Vetka M9.
//!
//! Every RSAT fallback is logged with a reason (never silently dropped),
//! per AGENTS.md M9 DoD. A fallback entry records the feature, the reason,
//! and a timestamp string.

use std::collections::HashMap;

/// A recorded RSAT fallback event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RsatFallbackEvent {
    /// The feature that fell back to RSAT.
    pub feature: String,
    /// Why it fell back.
    pub reason: String,
    /// Timestamp string (ISO-8601) of the fallback.
    pub timestamp: String,
}

/// The RSAT fallback log.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RsatFallbackLog {
    events: Vec<RsatFallbackEvent>,
    by_feature: HashMap<String, usize>,
}

impl RsatFallbackLog {
    /// Record a fallback for `feature` with `reason` at `timestamp`.
    /// Every reason is kept (none dropped).
    pub fn record(&mut self, feature: &str, reason: &str, timestamp: &str) {
        self.events.push(RsatFallbackEvent {
            feature: feature.into(),
            reason: reason.into(),
            timestamp: timestamp.into(),
        });
        *self.by_feature.entry(feature.into()).or_insert(0) += 1;
    }

    /// Number of recorded fallbacks.
    pub fn count(&self) -> usize {
        self.events.len()
    }

    /// Fallback count for a `feature`.
    pub fn count_for(&self, feature: &str) -> usize {
        self.by_feature.get(feature).copied().unwrap_or(0)
    }

    /// Whether any fallback was recorded.
    pub fn any_fallback(&self) -> bool {
        !self.events.is_empty()
    }

    /// All recorded events (for reporting).
    pub fn events(&self) -> &[RsatFallbackEvent] {
        &self.events
    }
}

/// Every RSAT fallback is logged with the reason (never dropped). Unit-tested.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rsat_fallback_records_reason_and_stays_non_empty() {
        let mut log = RsatFallbackLog::default();
        log.record(
            "dns_management",
            "no live DNS provider",
            "2026-12-01T09:00:00Z",
        );
        log.record(
            "forest_trusts",
            "no forest trust API",
            "2026-12-01T09:01:00Z",
        );
        assert_eq!(log.count(), 2);
        assert_eq!(log.count_for("dns_management"), 1);
        assert!(log.any_fallback());
    }

    #[test]
    fn rsat_fallback_reasons_are_not_dropped() {
        let mut log = RsatFallbackLog::default();
        log.record("gpo_editor", "separate product", "2026-12-01T09:02:00Z");
        let event = log.events().first().expect("record must be kept");
        assert_eq!(event.feature, "gpo_editor");
        assert_eq!(event.reason, "separate product");
        assert!(
            event.reason.contains("separate product"),
            "reason must be retained"
        );
    }

    #[test]
    fn rsat_fallback_log_empty_by_default() {
        let log = RsatFallbackLog::default();
        assert_eq!(log.count(), 0);
        assert!(!log.any_fallback());
    }
}
