#![allow(dead_code)]
//! Pilot clock for Vetka M9: ≥10 working days in pilot, weekends excluded,
//! with a stub override (AGENTS.md M9 DoD, stub-overridable).
//!
//! Pure date arithmetic (no wall clock). `advance` counts working days
//! (Mon–Fri) excluding weekends per a supplied calendar; the 10-working-day
//! floor is `MIN_WORKING_DAYS`. A stub override flips the satisfied flag.

use std::collections::HashSet;

/// The minimum working days required before a wider rollout (AGENTS.md M9).
pub const MIN_WORKING_DAYS: usize = 10;

/// The pilot clock state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PilotClock {
    /// Working days accumulated in the pilot.
    working_days: usize,
    /// Stub override: when true, the clock is treated as satisfied.
    stub_override: bool,
    /// Weekday numbers (1=Mon..7=Sun) that count as working days.
    work_weekdays: HashSet<u8>,
}

impl PilotClock {
    /// Build a clock with Mon–Fri as working days.
    pub fn new() -> Self {
        let mut work_weekdays = HashSet::new();
        for d in 1..=5 {
            work_weekdays.insert(d);
        }
        PilotClock {
            working_days: 0,
            stub_override: false,
            work_weekdays,
        }
    }

    /// Enable the stub override (satisfied regardless of count).
    pub fn set_stub_override(&mut self, value: bool) {
        self.stub_override = value;
    }

    /// Advance the clock by one calendar day; working days (Mon–Fri) count.
    pub fn advance(&mut self, weekday: u8) {
        if self.work_weekdays.contains(&weekday) {
            self.working_days += 1;
        }
    }

    /// True when the pilot clock has cleared (≥10 working days or overridden).
    pub fn satisfied(&self) -> bool {
        self.stub_override || self.working_days >= MIN_WORKING_DAYS
    }

    /// Working days accumulated.
    pub fn working_days(&self) -> usize {
        self.working_days
    }
}

/// Count working days in `weekdays` (1=Mon..7=Sun), excluding weekends.
pub fn count_working_days(weekdays: &[u8]) -> usize {
    let work: HashSet<u8> = (1..=5).collect();
    weekdays.iter().filter(|d| work.contains(d)).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pilot_clock_counts_only_weekdays() {
        let mut clock = PilotClock::new();
        // Mon(1)..Sun(7): Mon+Fri count, Sat/Sun don't.
        for day in &[1, 2, 3, 4, 5, 6, 7, 5, 6, 7] {
            clock.advance(*day);
        }
        assert_eq!(clock.working_days(), 6);
    }

    #[test]
    fn pilot_clock_clears_at_ten_working_days() {
        let mut clock = PilotClock::new();
        for _ in 0..MIN_WORKING_DAYS {
            clock.advance(2); // Tuesday
        }
        assert!(clock.satisfied());
    }

    #[test]
    fn pilot_clock_stub_override_satisfies_immediately() {
        let mut clock = PilotClock::new();
        clock.set_stub_override(true);
        assert!(clock.satisfied());
        assert_eq!(clock.working_days(), 0);
    }

    #[test]
    fn pilot_clock_weekends_excluded_not_counted() {
        assert_eq!(count_working_days(&[6, 7]), 0);
        assert_eq!(count_working_days(&[1, 2, 3, 4, 5]), 5);
        let mixed = (1..=7).collect::<Vec<_>>();
        assert_eq!(count_working_days(&mixed), 5);
    }
}
