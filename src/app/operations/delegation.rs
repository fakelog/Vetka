//! Delegation wizard write path for Vetka M5 (C-owned).
//!
//! Built-in task descriptors (owner / reset-password / read) plus a custom task
//! builder, exposed as the `app::operations::delegation` write path that the
//! Delegation-of-Control wizard and the live demo path call. This module never
//! writes to A's (`domain/security.rs`, `ui/properties/security.rs`) or B's
//! (`domain/effective_access.rs`, `ui/properties/effective_access.rs`) files;
//! it appends delegation ACEs through the domain descriptor only.

use crate::domain::delegation::DelegationTask;
use crate::domain::security::SecurityDescriptor;

/// Apply a delegation task to a security descriptor (append an allow ACE).
pub fn apply_delegation_task(sd: &mut SecurityDescriptor, task: &DelegationTask) {
    sd.dacl.push(task.to_ace());
}

/// Built-in template set the wizard picker shows first.
pub fn builtin_templates() -> Vec<DelegationTask> {
    crate::domain::delegation::builtin_templates()
}

/// Write path: apply a delegation task to a descriptor (the A-owned renderer
/// renders the result; this module never writes to A's files).
pub fn apply_delegation(sd: &mut SecurityDescriptor, task: &DelegationTask) {
    apply_delegation_task(sd, task);
}

/// Reset-password template: `Reset Password` + `Unlock account`.
pub fn reset_password_template(trustee: impl Into<String>) -> DelegationTask {
    DelegationTask::reset_password(trustee)
}

/// Read-only template: read general properties + read group membership.
pub fn read_only_template(trustee: impl Into<String>) -> DelegationTask {
    DelegationTask::read_only(trustee)
}

/// Owner-transfer template: write owner (not a real DC operation here).
pub fn take_ownership_template(trustee: impl Into<String>) -> DelegationTask {
    DelegationTask::take_ownership(trustee)
}

/// Custom task with an explicit access mask and applicability.
pub fn custom_template(
    name: impl Into<String>,
    trustee: impl Into<String>,
    access_mask: u32,
    applies_to: impl Into<String>,
) -> DelegationTask {
    DelegationTask::custom(name, trustee, access_mask, applies_to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::security::SecurityDescriptor;

    /// Built-in template creates the expected ACE set on a demo OU descriptor.
    #[test]
    fn builtin_reset_password_template_creates_expected_ace_on_demo_ou() {
        let mut sd = SecurityDescriptor::default();
        let task = reset_password_template("helpdesk");
        apply_delegation(&mut sd, &task);
        assert_eq!(sd.dacl.len(), 5);
        let ace = &sd.dacl[4];
        assert_eq!(ace.trustee, "helpdesk");
        assert_eq!(ace.access_mask, 0x00000021);
        assert_eq!(ace.ace_type, crate::domain::security::AceType::Allow);
        assert_eq!(ace.applies_to, "Descendant user objects");
        assert!(!ace.inherited);
    }

    /// Built-in read-only template on the demo OU descriptor keeps the mask.
    #[test]
    fn builtin_read_only_template_keeps_mask_and_applicability() {
        let mut sd = SecurityDescriptor::default();
        let task = read_only_template("Authenticated Users");
        apply_delegation(&mut sd, &task);
        assert_eq!(sd.dacl.len(), 5);
        let ace = &sd.dacl[4];
        assert_eq!(ace.access_mask, 0x00020094);
        assert_eq!(ace.applies_to, "Descendant objects");
    }

    /// Custom task picks target object/attribute rights (explicit mask).
    #[test]
    fn custom_task_picks_target_object_and_attribute_rights() {
        let task = custom_template(
            "Custom object/attribute rights",
            "demo_user",
            0x00020094,
            "User objects: read general attributes",
        );
        assert_eq!(task.access_mask, 0x00020094);
        assert_eq!(task.applies_to, "User objects: read general attributes");
        assert_eq!(task.name, "Custom object/attribute rights");
        assert_eq!(task.trustee, "demo_user");
    }

    /// `apply_delegation` and `apply_delegation_task` append the same ACE.
    #[test]
    fn apply_delegation_and_task_append_identical_ace() {
        let mut sd = SecurityDescriptor::default();
        let mut sd2 = SecurityDescriptor::default();
        let task = take_ownership_template("Domain Admins");
        apply_delegation(&mut sd, &task);
        apply_delegation_task(&mut sd2, &task);
        assert_eq!(sd.dacl.len(), sd2.dacl.len());
        assert_eq!(sd.dacl[4], sd2.dacl[4]);
        assert_eq!(sd.dacl[4].access_mask, 0x00020000);
    }

    /// Built-in template set the wizard picker shows is non-empty.
    #[test]
    fn builtin_templates_are_non_empty() {
        assert!(!builtin_templates().is_empty());
    }
}
