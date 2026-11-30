use super::ObjectId;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GroupScope {
    DomainLocal,
    #[default]
    Global,
    Universal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GroupType {
    #[default]
    Security,
    Distribution,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttributeValue {
    String(String),
    Int(i64),
    Bool(bool),
    DateTime(String),
    Binary(Vec<u8>),
    MultiString(Vec<String>),
    Dn(String),
}

impl AttributeValue {
    pub fn as_display_string(&self) -> String {
        match self {
            Self::String(s) | Self::Dn(s) | Self::DateTime(s) => s.clone(),
            Self::Int(i) => i.to_string(),
            Self::Bool(b) => {
                if *b {
                    "TRUE".into()
                } else {
                    "FALSE".into()
                }
            }
            Self::Binary(bytes) => format!("<Binary: {} bytes>", bytes.len()),
            Self::MultiString(list) => list.join("; "),
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Self::String(_) => "String",
            Self::Int(_) => "Integer",
            Self::Bool(_) => "Boolean",
            Self::DateTime(_) => "GeneralizedTime",
            Self::Binary(_) => "OctetString",
            Self::MultiString(_) => "MultiString",
            Self::Dn(_) => "DistinguishedName",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BitlockerKeyInfo {
    pub key_id: String,
    pub recovery_password: String,
    pub created_time: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AdAttributes {
    // Common properties
    pub display_name: String,
    pub description: String,
    pub mail: String,
    pub telephone_number: String,
    pub mobile: String,
    pub office: String,
    pub street_address: String,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub country: String,

    // User properties
    pub first_name: String,
    pub last_name: String,
    pub initials: String,
    pub sam_account_name: String,
    pub user_principal_name: String,
    pub title: String,
    pub department: String,
    pub company: String,
    pub manager: Option<ObjectId>,
    pub direct_reports: Vec<ObjectId>,
    pub user_account_control: u32,
    pub is_disabled: bool,
    pub is_locked: bool,
    pub must_change_pwd: bool,
    pub cannot_change_pwd: bool,
    pub pwd_never_expires: bool,
    pub smartcard_required: bool,
    pub account_expires: Option<String>,
    pub logon_hours: Vec<u8>,
    pub pwd_last_set: String,
    pub profile_path: String,
    pub script_path: String,
    pub home_directory: String,
    pub home_drive: String,
    pub member_of: Vec<ObjectId>,
    pub primary_group_id: u32,

    // Group properties
    pub group_scope: GroupScope,
    pub group_type: GroupType,
    pub members: Vec<ObjectId>,
    pub managed_by: Option<ObjectId>,
    pub manager_can_update_membership_list: bool,

    // Computer properties
    pub dns_host_name: String,
    pub operating_system: String,
    pub os_version: String,
    pub service_pack: String,
    pub location: String,
    pub laps_password: Option<String>,
    pub laps_expiration: Option<String>,
    pub bitlocker_recovery_keys: Vec<BitlockerKeyInfo>,

    // OU / Container properties
    pub protect_from_accidental_deletion: bool,

    // Resource properties (Shared Folder, Printer)
    pub unc_path: String,
    pub printer_model: String,

    // Technical / Metadata
    pub canonical_name: String,
    pub object_class: String,
    pub created: String,
    pub modified: String,
    pub usn: i64,
    pub object_guid: String,
    pub object_sid: String,

    // Secrets that must never be copied to a new principal.
    pub user_password: String,
    pub supplemental_credentials: Vec<u8>,

    // Dynamic attributes for Attribute Editor
    pub custom_attributes: HashMap<String, AttributeValue>,
}

impl AdAttributes {
    pub fn get_attribute_value(&self, key: &str) -> Option<AttributeValue> {
        match key {
            "displayName" => Some(AttributeValue::String(self.display_name.clone())),
            "description" => Some(AttributeValue::String(self.description.clone())),
            "mail" => Some(AttributeValue::String(self.mail.clone())),
            "telephoneNumber" => Some(AttributeValue::String(self.telephone_number.clone())),
            "mobile" => Some(AttributeValue::String(self.mobile.clone())),
            "physicalDeliveryOfficeName" => Some(AttributeValue::String(self.office.clone())),
            "streetAddress" => Some(AttributeValue::String(self.street_address.clone())),
            "l" => Some(AttributeValue::String(self.city.clone())),
            "st" => Some(AttributeValue::String(self.state.clone())),
            "postalCode" => Some(AttributeValue::String(self.postal_code.clone())),
            "c" => Some(AttributeValue::String(self.country.clone())),
            "sAMAccountName" => Some(AttributeValue::String(self.sam_account_name.clone())),
            "userPrincipalName" => Some(AttributeValue::String(self.user_principal_name.clone())),
            "givenName" => Some(AttributeValue::String(self.first_name.clone())),
            "sn" => Some(AttributeValue::String(self.last_name.clone())),
            "initials" => Some(AttributeValue::String(self.initials.clone())),
            "title" => Some(AttributeValue::String(self.title.clone())),
            "department" => Some(AttributeValue::String(self.department.clone())),
            "company" => Some(AttributeValue::String(self.company.clone())),
            "profilePath" => Some(AttributeValue::String(self.profile_path.clone())),
            "scriptPath" => Some(AttributeValue::String(self.script_path.clone())),
            "homeDirectory" => Some(AttributeValue::String(self.home_directory.clone())),
            "homeDrive" => Some(AttributeValue::String(self.home_drive.clone())),
            "userAccountControl" => Some(AttributeValue::Int(self.user_account_control as i64)),
            "dNSHostName" => Some(AttributeValue::String(self.dns_host_name.clone())),
            "operatingSystem" => Some(AttributeValue::String(self.operating_system.clone())),
            "operatingSystemVersion" => Some(AttributeValue::String(self.os_version.clone())),
            "whenCreated" => Some(AttributeValue::DateTime(self.created.clone())),
            "whenChanged" => Some(AttributeValue::DateTime(self.modified.clone())),
            "uSNCreated" | "uSNChanged" => Some(AttributeValue::Int(self.usn)),
            "objectGUID" => Some(AttributeValue::String(self.object_guid.clone())),
            "objectSid" => Some(AttributeValue::String(self.object_sid.clone())),
            other => self.custom_attributes.get(other).cloned(),
        }
    }

    pub fn set_attribute_value(&mut self, key: &str, val: AttributeValue) {
        match key {
            "displayName" => self.display_name = val.as_display_string(),
            "description" => self.description = val.as_display_string(),
            "mail" => self.mail = val.as_display_string(),
            "telephoneNumber" => self.telephone_number = val.as_display_string(),
            "mobile" => self.mobile = val.as_display_string(),
            "physicalDeliveryOfficeName" => self.office = val.as_display_string(),
            "streetAddress" => self.street_address = val.as_display_string(),
            "l" => self.city = val.as_display_string(),
            "st" => self.state = val.as_display_string(),
            "postalCode" => self.postal_code = val.as_display_string(),
            "c" => self.country = val.as_display_string(),
            "sAMAccountName" => self.sam_account_name = val.as_display_string(),
            "userPrincipalName" => self.user_principal_name = val.as_display_string(),
            "givenName" => self.first_name = val.as_display_string(),
            "sn" => self.last_name = val.as_display_string(),
            "initials" => self.initials = val.as_display_string(),
            "title" => self.title = val.as_display_string(),
            "department" => self.department = val.as_display_string(),
            "company" => self.company = val.as_display_string(),
            "profilePath" => self.profile_path = val.as_display_string(),
            "scriptPath" => self.script_path = val.as_display_string(),
            "homeDirectory" => self.home_directory = val.as_display_string(),
            "homeDrive" => self.home_drive = val.as_display_string(),
            "dNSHostName" => self.dns_host_name = val.as_display_string(),
            "operatingSystem" => self.operating_system = val.as_display_string(),
            "operatingSystemVersion" => self.os_version = val.as_display_string(),
            other => {
                self.custom_attributes.insert(other.to_string(), val);
            }
        }
    }
}
