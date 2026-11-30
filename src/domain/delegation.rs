//! Delegation wizard domain descriptors for Vetka M5 (C-owned).

use crate::domain::{Ace, AceType, SecurityDescriptor};

/// A delegation task descriptor the wizard can render and apply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DelegationTask {
    pub name: String,
    pub trustee: String,
    pub access_mask: u32,
    pub applies_to: String,
}

impl DelegationTask {
    /// Reset-password template: `Reset Password` + `Unlock account`.
    pub fn reset_password(trustee: impl Into<String>) -> Self {
        Self {
            name: "Сброс пароля и разблокировка".into(),
            trustee: trustee.into(),
            access_mask: 0x00000020 | 0x00000001,
            applies_to: "Descendant user objects".into(),
        }
    }

    /// Read-only template: read general properties + read group membership.
    pub fn read_only(trustee: impl Into<String>) -> Self {
        Self {
            name: "Чтение общих свойств и членства".into(),
            trustee: trustee.into(),
            access_mask: 0x00020094,
            applies_to: "Descendant objects".into(),
        }
    }

    /// Owner-transfer template: write owner (not a real DC operation here).
    pub fn take_ownership(trustee: impl Into<String>) -> Self {
        Self {
            name: "Смена владельца".into(),
            trustee: trustee.into(),
            access_mask: 0x00020000,
            applies_to: "This object only".into(),
        }
    }

    /// Custom task with an explicit access mask and applicability.
    pub fn custom(
        name: impl Into<String>,
        trustee: impl Into<String>,
        access_mask: u32,
        applies_to: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            trustee: trustee.into(),
            access_mask,
            applies_to: applies_to.into(),
        }
    }

    /// Convert the descriptor into an ACE the write path can apply.
    pub fn to_ace(&self) -> Ace {
        Ace {
            trustee: self.trustee.clone(),
            access_mask: self.access_mask,
            ace_type: AceType::Allow,
            inherited: false,
            applies_to: self.applies_to.clone(),
        }
    }
}

/// Built-in template set the wizard picker shows first.
pub fn builtin_templates() -> Vec<DelegationTask> {
    vec![
        DelegationTask::reset_password("Helpdesk"),
        DelegationTask::read_only("Authenticated Users"),
        DelegationTask::take_ownership("Domain Admins"),
    ]
}

/// Apply a delegation task to a security descriptor (append an allow ACE).
pub fn apply_delegation_task(sd: &mut SecurityDescriptor, task: &DelegationTask) {
    sd.dacl.push(task.to_ace());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_password_template_appends_allow_ace() {
        let mut sd = SecurityDescriptor::default();
        let task = DelegationTask::reset_password("helpdesk");
        apply_delegation_task(&mut sd, &task);
        assert_eq!(sd.dacl.len(), 5);
        assert_eq!(sd.dacl[4].access_mask, 0x00000021);
        assert_eq!(sd.dacl[4].ace_type, AceType::Allow);
    }

    #[test]
    fn custom_task_builds_explicit_descriptor() {
        let task =
            DelegationTask::custom("Custom read", "demo_user", 0x00020094, "This object only");
        assert_eq!(task.access_mask, 0x00020094);
        assert_eq!(task.applies_to, "This object only");
    }

    #[test]
    fn builtin_templates_are_non_empty() {
        assert!(!builtin_templates().is_empty());
    }
}
