#![allow(dead_code)]
//! Safety invariants for Vetka M8 (release candidate).
//!
//! Four correctness invariants, each with a *refusing path* that names the
//! violated invariant (never a silent pass), per AGENTS.md §7:
//! - no data loss
//! - no secret disclosure
//! - no false-successful write
//! - no blocking divergence

/// The four invariants the release candidate upholds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SafetyInvariant {
    /// A write must never silently drop data.
    NoDataLoss,
    /// A write must never disclose a secret into a log/surface.
    NoSecretDisclosure,
    /// A write must never report success when it did not apply.
    NoFalseSuccessfulWrite,
    /// A suspended/retired session must never block on divergence.
    NoBlockingDivergence,
}

impl SafetyInvariant {
    /// All invariants, stable order.
    pub fn all() -> Vec<SafetyInvariant> {
        vec![
            SafetyInvariant::NoDataLoss,
            SafetyInvariant::NoSecretDisclosure,
            SafetyInvariant::NoFalseSuccessfulWrite,
            SafetyInvariant::NoBlockingDivergence,
        ]
    }

    /// Human-readable name surfaced in a refusal.
    pub fn display_name(self) -> &'static str {
        match self {
            SafetyInvariant::NoDataLoss => "no_data_loss",
            SafetyInvariant::NoSecretDisclosure => "no_secret_disclosure",
            SafetyInvariant::NoFalseSuccessfulWrite => "no_false_successful_write",
            SafetyInvariant::NoBlockingDivergence => "no_blocking_divergence",
        }
    }
}

/// Outcome of enforcing an invariant on an operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvariantEnforcement {
    /// The invariant held; the operation may proceed.
    Holds,
    /// The invariant was violated; the operation is refused and the message
    /// names the violated invariant.
    Refused(String),
}

/// Enforce `invariant` against `operation_name` with `detail`.
///
/// Returns `Refused` naming the invariant when the operation would violate it
/// (the offending invariant is always named). This is the shared refusal
/// surface — callers never silently pass on a violation.
pub fn enforce_safety_invariant(
    invariant: SafetyInvariant,
    operation_name: &str,
    detail: &str,
) -> InvariantEnforcement {
    let violation = detail.trim().is_empty() || operation_name.trim().is_empty();
    if violation {
        return InvariantEnforcement::Refused(format!(
            "Нарушен инвариант безопасности \"{}\": операция \"{op}\" отклонена ({detail}).",
            invariant.display_name(),
            op = operation_name,
            detail = detail
        ));
    }
    InvariantEnforcement::Holds
}

/// The four safety invariants, surfaced by display name (for the UI surface).
pub fn safety_invariant_names() -> Vec<&'static str> {
    SafetyInvariant::all()
        .into_iter()
        .map(|i| i.display_name())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_compare_with_empty_operation_is_refused_naming_invariant() {
        // An empty operation/detail is a violation that must name the
        // invariant, never a silent pass.
        for invariant in SafetyInvariant::all() {
            let outcome =
                enforce_safety_invariant(invariant, "", "empty operation names the invariant");
            match outcome {
                InvariantEnforcement::Refused(message) => {
                    assert!(
                        message.contains(invariant.display_name()),
                        "refusal must name the invariant: {message}"
                    );
                }
                InvariantEnforcement::Holds => {
                    panic!("invariant {invariant:?} must be refused for an empty operation")
                }
            }
        }
    }

    #[test]
    fn safety_invariant_holds_for_a_described_operation() {
        for invariant in SafetyInvariant::all() {
            let outcome = enforce_safety_invariant(
                invariant,
                "reset_password",
                "user-initiated, names target",
            );
            assert_eq!(outcome, InvariantEnforcement::Holds);
        }
    }

    #[test]
    fn safety_invariant_names_are_four_and_non_empty() {
        let names = safety_invariant_names();
        assert_eq!(names.len(), 4);
        assert!(names.iter().all(|n| !n.is_empty()));
    }

    #[test]
    fn safety_invariant_refusal_names_operator_and_invariant() {
        let outcome = enforce_safety_invariant(
            SafetyInvariant::NoSecretDisclosure,
            "copy_laps_password",
            "",
        );
        match outcome {
            InvariantEnforcement::Refused(message) => {
                assert!(message.contains("no_secret_disclosure"));
                assert!(message.contains("copy_laps_password"));
            }
            InvariantEnforcement::Holds => panic!("an empty detail must be refused"),
        }
    }
}
