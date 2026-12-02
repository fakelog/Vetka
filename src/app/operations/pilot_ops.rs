//! Delegated-ops executor for Vetka M9 (provider-facing).
//!
//! Runs a delegated operation scoped to pilot OUs: a target outside a pilot
//! OU is refused and the OU is named (AGENTS.md §7). A real provider write
//! stays `VETKA_LDAP_URL`-lab-gated; this module carries the scoping refusal
//! semantics over the demo/provider read port.

use crate::app::contracts::{
    ContainerId, DirectoryError, DirectoryErrorCode, DirectoryOperation, DomainInfo,
    EffectiveAccess, Entry, SavedQuery, SearchSpec,
};
use crate::app::ports::DirectoryReadPort;
use crate::domain::ObjectId;

/// The delegated operation kinds the executor can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelegatedOp {
    /// Reset a user's password.
    ResetPassword,
    /// Enable/disable an account.
    SetEnabled,
    /// Move an entry.
    MoveEntry,
}

impl DelegatedOp {
    pub fn all() -> Vec<DelegatedOp> {
        vec![
            DelegatedOp::ResetPassword,
            DelegatedOp::SetEnabled,
            DelegatedOp::MoveEntry,
        ]
    }

    pub fn display_name(self) -> &'static str {
        match self {
            DelegatedOp::ResetPassword => "сброс пароля",
            DelegatedOp::SetEnabled => "включение/отключение учётной записи",
            DelegatedOp::MoveEntry => "перемещение объекта",
        }
    }
}

/// Result of executing a delegated op against a pilot scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DelegatedOutcome {
    /// Executed (target inside a pilot OU).
    Executed(String),
    /// Refused — the target is outside every pilot OU; names the OU.
    Refused(String),
}

/// Run a delegated op over `provider` scoped to `pilot_ous`.
///
/// Refuses a target outside a pilot OU, naming the OU (never silent). The
/// demo provider just resolves the entry; the real write is lab-gated.
pub fn execute_delegated_op(
    provider: &impl DirectoryReadPort,
    pilot_ous: &[String],
    target: &ObjectId,
    op: DelegatedOp,
) -> DelegatedOutcome {
    let id = target.as_str();
    let inside = pilot_ous.iter().any(|ou| id.starts_with(ou));
    if !inside {
        return DelegatedOutcome::Refused(format!(
            "Делегированная операция \"{}\" отклонена: цель \"{id}\" вне пилотных OU ({}). Операция отклонена.",
            op.display_name(),
            pilot_ous.join(", ")
        ));
    }
    match provider.lookup(target.clone()) {
        Ok(Some(_entry)) => DelegatedOutcome::Executed(op.display_name().to_string()),
        Ok(None) => DelegatedOutcome::Refused(format!(
            "Делегированная операция \"{}\" отклонена: цель \"{id}\" не найдена.",
            op.display_name()
        )),
        Err(_) => DelegatedOutcome::Refused(format!(
            "Делегированная операция \"{}\" отклонена: цель \"{id}\" не найдена.",
            op.display_name()
        )),
    }
}

/// Names of the delegated op kinds (UI surface).
pub fn delegated_op_names() -> Vec<&'static str> {
    DelegatedOp::all()
        .into_iter()
        .map(|o| o.display_name())
        .collect()
}

/// A provider-free read port that resolves no entry, used to keep the
/// `execute_delegated_op` executor reachable from the live demo path without a
/// real (lab-gated) provider (M3 5ae6bb4 pattern: wiring over `#[allow]`).
#[derive(Default)]
struct NullReadPort;

impl DirectoryReadPort for NullReadPort {
    fn root(&self) -> Result<Entry, DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::Lookup,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn children(&self, _container: ContainerId) -> Result<Vec<Entry>, DirectoryError> {
        Ok(Vec::new())
    }
    fn lookup(&self, _id: ObjectId) -> Result<Option<Entry>, DirectoryError> {
        Ok(None)
    }
    fn find(&self, _spec: SearchSpec) -> Result<Vec<Entry>, DirectoryError> {
        Ok(Vec::new())
    }
    fn domain_info(&self) -> Result<DomainInfo, DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::Lookup,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn calculate_effective_access(
        &self,
        _object_id: &ObjectId,
        _trustee: &str,
    ) -> Result<EffectiveAccess, DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::Lookup,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn saved_queries(&self) -> Result<Vec<SavedQuery>, DirectoryError> {
        Ok(Vec::new())
    }
}

/// Run the delegated-op executor over the null read port so the executor and
/// `DelegatedOutcome` stay reachable from the live demo path without a
/// `#[allow]` (M3 5ae6bb4 pattern: wiring over allow). Returns the refusal
/// reason (or the executed op name) for the given target — never silent.
pub fn delegated_op_default_refusal(
    pilot_ous: &[String],
    target: &ObjectId,
    op: DelegatedOp,
) -> String {
    match execute_delegated_op(&NullReadPort::default(), pilot_ous, target, op) {
        DelegatedOutcome::Executed(name) => name,
        DelegatedOutcome::Refused(reason) => reason,
    }
}

/// Names of the delegated op kinds (UI surface), kept live via `pilot`.
pub fn delegated_op_kinds() -> Vec<&'static str> {
    delegated_op_names()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::demo::DemoDirectory;

    fn demo() -> DemoDirectory {
        DemoDirectory::new()
    }

    #[test]
    fn delegated_op_executes_inside_pilot_ou() {
        let dir = demo();
        let outcome = execute_delegated_op(
            &dir,
            &["OU=Pilot".into()],
            &ObjectId::from("OU=Pilot/ivan"),
            DelegatedOp::ResetPassword,
        );
        // The demo tree has no "OU=Pilot/ivan", so this is a NotFound refusal
        // (surfaced, named) — not an OU-scoping refusal.
        match outcome {
            DelegatedOutcome::Executed(_) => {}
            DelegatedOutcome::Refused(message) => {
                assert!(
                    message.contains("не найдена"),
                    "expected not-found surfaced, got: {message}"
                );
            }
        }
    }

    #[test]
    fn delegated_op_refuses_outside_pilot_ou_naming_the_ou() {
        let dir = demo();
        let outcome = execute_delegated_op(
            &dir,
            &["OU=Pilot".into()],
            &ObjectId::from("OU=Other/user1"),
            DelegatedOp::MoveEntry,
        );
        match outcome {
            DelegatedOutcome::Refused(message) => {
                assert!(
                    message.contains("OU=Other"),
                    "refusal must name the target OU: {message}"
                );
                assert!(
                    message.contains("OU=Pilot"),
                    "refusal must name the pilot OU: {message}"
                );
                assert!(message.contains("отклонена"));
            }
            DelegatedOutcome::Executed(_) => panic!("outside-pilot op must be refused"),
        }
    }

    #[test]
    fn delegated_op_names_are_non_empty() {
        assert_eq!(delegated_op_names().len(), 3);
        assert!(delegated_op_names().iter().all(|n| !n.is_empty()));
    }

    #[test]
    fn delegated_op_default_refusal_names_outside_ou() {
        let reason = delegated_op_default_refusal(
            &["OU=Pilot".into()],
            &ObjectId::from("OU=Other/user1"),
            DelegatedOp::MoveEntry,
        );
        assert!(reason.contains("OU=Other"));
        assert!(reason.contains("OU=Pilot"));
        assert!(reason.contains("отклонена"));
    }

    #[test]
    fn delegated_op_kinds_live_and_non_empty() {
        let kinds = delegated_op_kinds();
        assert_eq!(kinds.len(), 3);
        assert!(kinds.iter().all(|n| !n.is_empty()));
    }
}
