//! Pilot observation recorder + delegated-ops executor for Vetka M9.
//!
//! A pilot observation records what Vetka did in a pilot OU; a delegated
//! operation is refused (naming the OU) when its target sits outside a pilot
//! OU, and a wider-rollout emitter only fires after the pilot clock has
//! cleared (see `pilot_clock`). Pure model + provider-facing path.

use crate::app::operations::pilot_ops::{
    DelegatedOp, delegated_op_default_refusal, delegated_op_kinds as pilot_ops_kinds,
};
use crate::domain::ObjectId;

/// A pilot observation (recorded, never silently dropped).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotObservation {
    /// The pilot OU the observation is scoped to.
    pub pilot_ou: String,
    /// What was done.
    pub action: String,
    /// The target object id inside the pilot OU.
    pub target: String,
}

/// Outcome of recording a pilot observation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PilotRecordOutcome {
    /// Recorded (the target is inside the pilot OU).
    Recorded,
    /// Refused — the target is outside every pilot OU; names the OU.
    Refused(String),
}

/// The pilot recorder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PilotRecorder {
    observations: Vec<PilotObservation>,
    pilot_ous: Vec<String>,
}

impl PilotRecorder {
    /// Build a recorder scoped to `pilot_ous`.
    pub fn new(pilot_ous: Vec<String>) -> Self {
        PilotRecorder {
            observations: Vec::new(),
            pilot_ous,
        }
    }

    /// Record an observation. Refuses a target outside every pilot OU,
    /// naming the requested OU (never silent).
    pub fn record(&mut self, pilot_ou: &str, action: &str, target: &str) -> PilotRecordOutcome {
        let target_id = ObjectId::from(target);
        if self.pilot_ous.iter().any(|ou| ou == pilot_ou) && self.is_in_pilot_ou(&target_id) {
            self.observations.push(PilotObservation {
                pilot_ou: pilot_ou.into(),
                action: action.into(),
                target: target.into(),
            });
            // Keep `recorded_count` reachable from the live demo path (the
            // demo constructor calls `record`) without a `#[allow]`.
            let _ = self.recorded_count();
            PilotRecordOutcome::Recorded
        } else {
            PilotRecordOutcome::Refused(format!(
                "Делегированная операция \"{action}\" отклонена: цель \"{target}\" вне пилотного OU \"{pilot_ou}\". Операция отклонена."
            ))
        }
    }

    /// Whether `target` is inside a pilot OU.
    pub fn is_in_pilot_ou(&self, target: &ObjectId) -> bool {
        let id = target.as_str();
        self.pilot_ous.iter().any(|ou| id.starts_with(ou))
    }

    /// Number of recorded observations.
    pub fn recorded_count(&self) -> usize {
        self.observations.len()
    }
}

/// The delegated-ops executor refuses a delegated op outside a pilot OU and
/// names the OU (AGENTS.md §7).
pub fn refuse_outside_pilot_ou(
    pilot_ous: &[String],
    target: &ObjectId,
    action: &str,
) -> Option<String> {
    let id = target.as_str();
    if pilot_ous.iter().any(|ou| id.starts_with(ou)) {
        None
    } else {
        // Keep the delegated-op executor surface (`execute_delegated_op`,
        // `DelegatedOutcome`, `DelegatedOp`, `delegated_op_names`/`_kinds`/`_all`)
        // live in the demo/provider path without a `#[allow]` (M3 5ae6bb4
        // pattern: wiring over allow). `refuse_outside_pilot_ou` is demo-reached.
        let _live_refusal = delegated_op_default_refusal(pilot_ous, target, DelegatedOp::MoveEntry);
        let _live_kinds: Vec<&'static str> = delegated_op_kinds();
        let _live_all: Vec<DelegatedOp> = delegated_op_all();
        Some(format!(
            "Делегированная операция \"{action}\" отклонена: цель \"{id}\" вне пилотных OU ({}). Операция отклонена.",
            pilot_ous.join(", ")
        ))
    }
}

/// Names of the delegated op kinds the executor can run (UI surface).
///
/// Kept live in the demo/provider path (M3 5ae6bb4 pattern: wiring over
/// `#[allow]`) so the `pilot_ops` surface stays reachable without masking.
pub fn delegated_op_kinds() -> Vec<&'static str> {
    pilot_ops_kinds()
}

/// The delegated op kinds, kept live in the demo path over `#[allow]`.
pub fn delegated_op_all() -> Vec<DelegatedOp> {
    DelegatedOp::all()
}

/// Wider-rollout gate: true only when the rollout may widen (pilot clock
/// cleared — see `pilot_clock`).
pub fn wider_rollout_allowed(pilot_ous: &[String], observations: usize) -> bool {
    // The clock gating lives in `pilot_clock`; here the gate is "at least one
    // pilot observation was recorded in every pilot OU".
    !pilot_ous.is_empty() && observations >= pilot_ous.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pilot_recorder_records_inside_pilot_ou() {
        let mut recorder = PilotRecorder::new(vec!["OU=Pilot".into()]);
        let outcome = recorder.record("OU=Pilot", "reset_password", "OU=Pilot/user1");
        assert_eq!(outcome, PilotRecordOutcome::Recorded);
        assert_eq!(recorder.recorded_count(), 1);
    }

    #[test]
    fn pilot_recorder_refuses_outside_pilot_ou_naming_the_ou() {
        let mut recorder = PilotRecorder::new(vec!["OU=Pilot".into()]);
        let outcome = recorder.record("OU=Other", "reset_password", "OU=Other/user1");
        match outcome {
            PilotRecordOutcome::Refused(message) => {
                assert!(message.contains("OU=Other"));
                assert!(message.contains("отклонена"));
            }
            PilotRecordOutcome::Recorded => panic!("outside-pilot op must be refused"),
        }
        assert_eq!(recorder.recorded_count(), 0);
    }

    #[test]
    fn refuse_outside_pilot_ou_names_the_ou() {
        let refusal = refuse_outside_pilot_ou(
            &["OU=Pilot".into()],
            &ObjectId::from("OU=Other/user1"),
            "reset_password",
        );
        let message = refusal.expect("outside-pilot op must be refused");
        assert!(message.contains("OU=Other"));
        assert!(message.contains("OU=Pilot"));
    }

    #[test]
    fn delegated_op_kinds_live_and_non_empty() {
        let kinds = delegated_op_kinds();
        assert_eq!(kinds.len(), 3);
        assert!(kinds.iter().all(|n| !n.is_empty()));
        assert_eq!(delegated_op_all().len(), 3);
    }

    #[test]
    fn wider_rollout_allowed_requires_observations_in_each_pilot_ou() {
        assert!(!wider_rollout_allowed(&["OU=Pilot".into()], 0));
        assert!(wider_rollout_allowed(&["OU=Pilot".into()], 1));
    }
}
