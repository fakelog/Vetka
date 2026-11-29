//! Typed outgoing ports for directory operations.

use super::contracts::{
    AdAttributes, ContainerId, DeleteMode, DirectoryError, DomainInfo, EffectiveAccess, Entry,
    EntryPatch, ObjectId, ObjectKind, SavedQuery, SearchSpec,
};

pub(crate) trait DirectoryReadPort {
    fn root(&self) -> Result<Entry, DirectoryError>;
    fn children(&self, container: ContainerId) -> Result<Vec<Entry>, DirectoryError>;
    fn lookup(&self, id: ObjectId) -> Result<Option<Entry>, DirectoryError>;
    fn find(&self, spec: SearchSpec) -> Result<Vec<Entry>, DirectoryError>;
    fn domain_info(&self) -> Result<DomainInfo, DirectoryError>;
    fn calculate_effective_access(
        &self,
        object_id: &ObjectId,
        trustee: &str,
    ) -> Result<EffectiveAccess, DirectoryError>;
    fn saved_queries(&self) -> Result<Vec<SavedQuery>, DirectoryError>;
}

pub(crate) trait DirectoryWritePort {
    fn update(&mut self, id: ObjectId, patch: EntryPatch) -> Result<(), DirectoryError>;
    fn delete(&mut self, id: ObjectId, mode: DeleteMode) -> Result<(), DirectoryError>;
    fn create_entry(
        &mut self,
        parent: &ObjectId,
        kind: ObjectKind,
        name: &str,
        attributes: AdAttributes,
    ) -> Result<ObjectId, DirectoryError>;
    fn reset_password(
        &mut self,
        id: &ObjectId,
        new_pwd: &str,
        must_change: bool,
        unlock: bool,
    ) -> Result<(), DirectoryError>;
    fn set_enabled(&mut self, id: &ObjectId, enabled: bool) -> Result<(), DirectoryError>;
    fn rename(&mut self, id: &ObjectId, new_name: &str) -> Result<(), DirectoryError>;
    fn move_entry(&mut self, id: &ObjectId, new_parent: &ObjectId) -> Result<(), DirectoryError>;
    fn add_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError>;
    fn remove_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError>;
    fn transfer_fsmo_role(
        &mut self,
        role_name: &str,
        target_dc: &str,
    ) -> Result<(), DirectoryError>;
    fn raise_dfl(&mut self, new_level: &str) -> Result<(), DirectoryError>;
    fn set_active_dc(&mut self, dc_name: &str) -> Result<(), DirectoryError>;
    fn add_saved_query(&mut self, query: SavedQuery) -> Result<(), DirectoryError>;
}
