#![allow(dead_code)]
//! Mandatory ADUC walkthrough registry for Vetka M9.
//!
//! The M9 DoD requires zero open mandatory ADUC walkthroughs for the claimed
//! profile. This registry records each mandatory walkthrough and whether it is
//! completed. The M9 assertion "zero open mandatory walkthroughs for the
//! claimed profile" is `zero_open_for_profile`: fully-covered profiles yield 0
//! open; profiles that are not fully covered keep a non-zero open count
//! (surfaced honestly, never faked to 0).

/// A mandatory ADUC walkthrough.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Walkthrough {
    /// Stable walkthrough id.
    pub id: String,
    /// The profile this walkthrough belongs to.
    pub profile: String,
    /// Whether the walkthrough is completed for the claimed profile.
    pub completed: bool,
}

/// The mandatory ADUC walkthrough registry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WalkthroughRegistry {
    walkthroughs: Vec<Walkthrough>,
}

impl WalkthroughRegistry {
    /// The canonical mandatory walkthrough set (ADUC-parity list).
    pub fn mandatory() -> Self {
        WalkthroughRegistry {
            walkthroughs: vec![
                Walkthrough {
                    id: "create_user".into(),
                    profile: "operator".into(),
                    completed: false,
                },
                Walkthrough {
                    id: "reset_password".into(),
                    profile: "operator".into(),
                    completed: false,
                },
                Walkthrough {
                    id: "unlock_account".into(),
                    profile: "operator".into(),
                    completed: false,
                },
                Walkthrough {
                    id: "group_membership".into(),
                    profile: "operator".into(),
                    completed: false,
                },
                Walkthrough {
                    id: "move_entry".into(),
                    profile: "operator".into(),
                    completed: false,
                },
                Walkthrough {
                    id: "edit_attributes".into(),
                    profile: "operator".into(),
                    completed: false,
                },
            ],
        }
    }

    /// Complete a walkthrough for a profile. Unknown id => surfaced (error string).
    pub fn complete(&mut self, id: &str, profile: &str) -> Option<String> {
        if let Some(w) = self
            .walkthroughs
            .iter_mut()
            .find(|w| w.id == id && w.profile == profile)
        {
            w.completed = true;
            None
        } else {
            Some(format!(
                "Walkthrough \"{id}\" for profile \"{profile}\" не найден. Пройдено не зафиксировано."
            ))
        }
    }

    /// Count of mandatory walkthroughs.
    pub fn mandatory_count(&self) -> usize {
        self.walkthroughs.len()
    }

    /// Open (incomplete) walkthrough count for `profile`.
    pub fn open_count_for(&self, profile: &str) -> usize {
        self.walkthroughs
            .iter()
            .filter(|w| w.profile == profile && !w.completed)
            .count()
    }

    /// The M9 DoD assertion: zero open mandatory walkthroughs for `profile`.
    /// Fully-covered profiles => 0; non-fully-covered => non-zero (honest).
    pub fn zero_open_for_profile(&self, profile: &str) -> bool {
        self.open_count_for(profile) == 0
    }
}

/// The set of claimed profiles in the registry.
pub fn claimed_profiles() -> Vec<&'static str> {
    vec!["operator"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_mandatory_set_is_non_empty() {
        let registry = WalkthroughRegistry::mandatory();
        assert!(registry.mandatory_count() > 0);
        assert!(!registry.zero_open_for_profile("operator"));
    }

    #[test]
    fn zero_open_for_fully_covered_profile_is_zero() {
        let mut registry = WalkthroughRegistry::mandatory();
        let all: Vec<String> = registry.walkthroughs.iter().map(|w| w.id.clone()).collect();
        for id in all {
            registry.complete(&id, "operator");
        }
        assert_eq!(registry.open_count_for("operator"), 0);
        assert!(registry.zero_open_for_profile("operator"));
    }

    #[test]
    fn incomplete_profile_keeps_non_zero_open_honestly() {
        let registry = WalkthroughRegistry::mandatory();
        assert_ne!(
            registry.open_count_for("operator"),
            0,
            "non-fully-covered profile must keep non-zero open, never faked to 0"
        );
    }

    #[test]
    fn complete_unknown_walkthrough_is_surfaced_not_silent() {
        let mut registry = WalkthroughRegistry::mandatory();
        let result = registry.complete("no_such_walkthrough", "operator");
        assert!(result.is_some(), "unknown walkthrough must be surfaced");
        assert_eq!(
            registry.open_count_for("operator"),
            registry.mandatory_count()
        );
    }

    #[test]
    fn zero_open_flips_to_zero_only_after_all_mandatory_completed() {
        let mut registry = WalkthroughRegistry::mandatory();
        let count = registry.mandatory_count();
        assert_eq!(registry.open_count_for("operator"), count);
        assert!(!registry.zero_open_for_profile("operator"));
        // Completing all but one keeps a non-zero open count (never faked to 0).
        let ids: Vec<String> = registry.walkthroughs.iter().map(|w| w.id.clone()).collect();
        for id in &ids[..count - 1] {
            assert!(registry.complete(id, "operator").is_none());
            assert_ne!(registry.open_count_for("operator"), 0);
            assert!(!registry.zero_open_for_profile("operator"));
        }
        // The final completion flips the M9 assertion to 0.
        assert!(registry.complete(&ids[count - 1], "operator").is_none());
        assert_eq!(registry.open_count_for("operator"), 0);
        assert!(registry.zero_open_for_profile("operator"));
    }
}
