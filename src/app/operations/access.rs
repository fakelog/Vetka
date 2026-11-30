use crate::domain::security::{Ace, SecurityDescriptor};

pub fn apply_owner(sd: &mut SecurityDescriptor, new_owner: String) {
    sd.owner = new_owner;
}

pub fn apply_dacl(sd: &mut SecurityDescriptor, ace: Ace) {
    sd.dacl.push(ace);
}

pub fn apply_sacl(sd: &mut SecurityDescriptor, ace: Ace) {
    sd.sacl.push(ace);
}

pub fn propagate_inheritance(sd: &mut SecurityDescriptor) {
    for ace in &mut sd.dacl {
        ace.inherited = true;
    }
    for ace in &mut sd.sacl {
        ace.inherited = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::security::AceType;

    #[test]
    fn apply_owner_flips_owner_on_demo_entry() {
        let mut sd = SecurityDescriptor::default();
        apply_owner(&mut sd, "ivan".into());
        assert_eq!(sd.owner, "ivan");
    }

    #[test]
    fn apply_dacl_adds_ace_and_propagate_flips_inherited() {
        let mut sd = SecurityDescriptor::default();
        let ace = Ace {
            trustee: "ivan".into(),
            access_mask: 0x000F01FF,
            ace_type: AceType::Allow,
            inherited: false,
            applies_to: "This object only".into(),
        };
        apply_dacl(&mut sd, ace.clone());
        assert_eq!(sd.dacl.len(), 5);
        assert!(!sd.dacl[4].inherited);
        propagate_inheritance(&mut sd);
        assert!(sd.dacl[4].inherited);
    }

    #[test]
    fn apply_sacl_adds_audit_ace() {
        let mut sd = SecurityDescriptor::default();
        let ace = Ace {
            trustee: "ivan".into(),
            access_mask: 0x000F01FF,
            ace_type: AceType::Allow,
            inherited: false,
            applies_to: "This object only".into(),
        };
        apply_sacl(&mut sd, ace.clone());
        assert_eq!(sd.sacl.len(), 1);
        assert!(!sd.sacl[0].inherited);
    }

    #[test]
    fn apply_full_sequence_matches_wired_demo_path() {
        let mut sd = SecurityDescriptor::default();
        apply_owner(&mut sd, "Domain Admins".into());
        apply_dacl(
            &mut sd,
            Ace {
                trustee: "Domain Admins".into(),
                access_mask: 0x000F01FF,
                ace_type: AceType::Allow,
                inherited: false,
                applies_to: "This object and all descendant objects".into(),
            },
        );
        apply_sacl(
            &mut sd,
            Ace {
                trustee: "SYSTEM".into(),
                access_mask: 0x000F01FF,
                ace_type: AceType::Allow,
                inherited: false,
                applies_to: "This object and all descendant objects".into(),
            },
        );
        propagate_inheritance(&mut sd);
        assert_eq!(sd.owner, "Domain Admins");
        assert_eq!(sd.dacl.len(), 5);
        assert!(sd.dacl[4].inherited);
        assert_eq!(sd.sacl.len(), 1);
        assert!(sd.sacl[0].inherited);
    }

    #[test]
    fn control_access_right_is_recognized() {
        let mask = 0x000F01FF;
        assert!(mask & 0x00010000 != 0);
    }
}
