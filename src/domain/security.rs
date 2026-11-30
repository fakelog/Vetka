#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AceType {
    Allow,
    Deny,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ace {
    pub trustee: String,
    pub access_mask: u32,
    pub ace_type: AceType,
    pub inherited: bool,
    pub applies_to: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecurityDescriptor {
    pub owner: String,
    pub dacl: Vec<Ace>,
    pub sacl: Vec<Ace>,
}

impl Default for SecurityDescriptor {
    fn default() -> Self {
        Self {
            owner: "Domain Admins".into(),
            dacl: vec![
                Ace {
                    trustee: "Domain Admins".into(),
                    access_mask: 0x000F01FF, // Full Control
                    ace_type: AceType::Allow,
                    inherited: false,
                    applies_to: "This object and all descendant objects".into(),
                },
                Ace {
                    trustee: "Enterprise Admins".into(),
                    access_mask: 0x000F01FF,
                    ace_type: AceType::Allow,
                    inherited: false,
                    applies_to: "This object and all descendant objects".into(),
                },
                Ace {
                    trustee: "SYSTEM".into(),
                    access_mask: 0x000F01FF,
                    ace_type: AceType::Allow,
                    inherited: false,
                    applies_to: "This object and all descendant objects".into(),
                },
                Ace {
                    trustee: "Authenticated Users".into(),
                    access_mask: 0x00020094, // Read
                    ace_type: AceType::Allow,
                    inherited: true,
                    applies_to: "This object only".into(),
                },
            ],
            sacl: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectiveAccess {
    pub trustee: String,
    pub permissions: Vec<String>,
    pub limitations: Vec<String>,
}
