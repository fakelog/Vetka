pub mod adminsd;
mod attributes;
pub(crate) mod bitlocker;
pub(crate) mod delegation;
pub(crate) mod domain;
pub(crate) mod effective_access;
pub(crate) mod ext;
pub(crate) mod laps;
pub(crate) mod r#move;
pub(crate) mod query;
pub(crate) mod rodc;
pub(crate) mod schema;
pub(crate) mod security;

pub use attributes::{AdAttributes, AttributeValue, BitlockerKeyInfo, GroupScope, GroupType};
pub use laps::{
    LapsPassword, LapsReadOutcome, LapsRight, is_expired, refuse_encrypted_variant_right,
};

pub use query::{SavedQuery, escape_filter_value, validate_ldap_filter};
pub use security::EffectiveAccess;
pub use security::{Ace, AceType, SecurityDescriptor};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ObjectId(String);

impl ObjectId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for ObjectId {
    fn from(s: &str) -> Self {
        Self(s.to_string())
    }
}

impl From<String> for ObjectId {
    fn from(s: String) -> Self {
        Self(s)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ObjectKind {
    Domain,
    Unit,
    User,
    Group,
    Computer,
    Contact,
    SharedFolder,
    Printer,
    Container,
}

impl ObjectKind {
    pub fn is_container(self) -> bool {
        matches!(self, Self::Domain | Self::Unit | Self::Container)
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Domain => "Домен",
            Self::Unit => "Подразделение",
            Self::User => "Пользователь",
            Self::Group => "Группа",
            Self::Computer => "Компьютер",
            Self::Contact => "Контакт",
            Self::SharedFolder => "Общая папка",
            Self::Printer => "Принтер",
            Self::Container => "Контейнер",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub id: ObjectId,
    pub parent: Option<ObjectId>,
    pub kind: ObjectKind,
    pub name: String,
    pub description: String,
    pub attributes: AdAttributes,
    pub security: SecurityDescriptor,
}

pub(crate) enum DeletionError {
    ProtectedObject,
    ContainerNotEmpty,
}

impl Entry {
    pub(crate) fn validate_deletion(
        &self,
        has_children: bool,
        recursive: bool,
    ) -> Result<(), DeletionError> {
        if self.attributes.protect_from_accidental_deletion {
            return Err(DeletionError::ProtectedObject);
        }

        if has_children && !recursive {
            return Err(DeletionError::ContainerNotEmpty);
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FsmoRoles {
    pub rid_master: String,
    pub pdc_emulator: String,
    pub infrastructure_master: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DomainInfo {
    pub domain_name: String,
    pub netbios_name: String,
    pub dfl: String,
    pub domain_controllers: Vec<String>,
    pub active_dc: String,
    /// True when the connected DC is a Global Catalog (RootDSE isGlobalCatalogReady).
    pub is_gc: bool,
    pub fsmo: FsmoRoles,
}

#[cfg(test)]
mod tests {
    use super::{AdAttributes, DomainInfo, Entry, ObjectId, ObjectKind};
    use crate::directory;

    #[test]
    fn domain_legacy_facade_round_trip() {
        let id = ObjectId::from("facade_test");
        let kind = ObjectKind::User;
        let attributes = AdAttributes::default();

        let facade_id: directory::ObjectId = id.clone();
        let facade_kind: directory::ObjectKind = kind;
        let facade_attributes: directory::AdAttributes = attributes;
        let entry: Entry = directory::Entry {
            id: facade_id,
            parent: None,
            kind: facade_kind,
            name: "Facade compatibility test".into(),
            description: String::new(),
            attributes: facade_attributes,
            security: Default::default(),
        };
        let _: fn(DomainInfo) -> directory::DomainInfo = |info| info;

        assert_eq!(entry.id, id);
        assert_eq!(entry.kind, kind);
    }
}
