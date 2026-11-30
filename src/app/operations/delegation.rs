//! Delegation wizard templates for Vetka M5 (C-owned).
//!
//! Built-in task descriptors (owner/reset-password/read) plus a custom task
//! builder. The wizard writes through `app::operations::delegate`, never
//! through A's or B's files.

//! Delegation wizard operations for Vetka M5 (C-owned).
//!
//! Built-in task descriptors (owner / reset-password / read) plus a custom
//! task builder. The wizard writes through this module, never through A's or
//! B's files.

use crate::domain::{Ace, AceType, DelegationTask, SecurityDescriptor};

/// Apply a delegation task to a security descriptor (append an allow ACE).
pub fn apply_delegation_task(sd: &mut SecurityDescriptor, task: &DelegationTask) {
    sd.dacl.push(task.to_ace());
}

/// Built-in template set the wizard picker shows first.
pub fn builtin_templates() -> Vec<DelegationTask> {
    crate::domain::builtin_templates()
}

/// Write path: apply a delegation task to a descriptor (the A-owned renderer
/// renders the result; this module never writes to A's files).
pub fn apply_delegation(sd: &mut SecurityDescriptor, task: &DelegationTask) {
    apply_delegation_task(sd, task);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_password_template_appends_allow_ace() {
        let mut sd = SecurityDescriptor::default();
        let task = DelegationTask::reset_password("helpdesk");
        apply_delegation(&mut sd, &task);
        assert_eq!(sd.dacl.len(), 5);
        assert_eq!(sd.dacl[4].access_mask, 0x00000021);
        assert_eq!(sd.dacl[4].ace_type, AceType::Allow);
    }

    #[test]
    fn custom_task_keeps_explicit_mask_and_applicability() {
        let task = DelegationTask::custom(
            "Custom read",
            "demo_user",
            0x00020094,
            "This object only",
        );
        assert_eq!(task.access_mask, 0x00020094);
        assert_eq!(task.applies_to, "This object only");
    }

    #[test]
    fn builtin_templates_are_non_empty() {
        assert!(!builtin_templates().is_empty());
    }
}
