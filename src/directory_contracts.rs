//! Legacy directory contracts shared by the compatibility facade and the demo provider.

use crate::domain::{
    AdAttributes, DomainInfo, EffectiveAccess, Entry, ObjectId, ObjectKind, SavedQuery,
};

pub trait DirectoryReader {
    fn root(&self) -> Entry;
    fn lookup(&self, id: &ObjectId) -> Option<Entry>;
    fn children(&self, container: &ObjectId) -> Vec<Entry>;
    fn search(&self, query: &str) -> Vec<Entry>;
    fn evaluate_query(&self, root: &ObjectId, subtree: bool, ldap_filter: &str) -> Vec<Entry>;
    fn domain_info(&self) -> DomainInfo;
    fn calculate_effective_access(&self, object_id: &ObjectId, trustee: &str) -> EffectiveAccess;
    fn saved_queries(&self) -> Vec<SavedQuery>;
}

pub trait DirectoryEditor {
    fn describe(&mut self, id: &ObjectId, description: String) -> Result<(), String>;
    fn create_entry(
        &mut self,
        parent: &ObjectId,
        kind: ObjectKind,
        name: &str,
        attributes: AdAttributes,
    ) -> Result<ObjectId, String>;
    fn update_attributes(&mut self, id: &ObjectId, attributes: AdAttributes) -> Result<(), String>;
    fn reset_password(
        &mut self,
        id: &ObjectId,
        new_pwd: &str,
        must_change: bool,
        unlock: bool,
    ) -> Result<(), String>;
    fn set_enabled(&mut self, id: &ObjectId, enabled: bool) -> Result<(), String>;
    fn rename(&mut self, id: &ObjectId, new_name: &str) -> Result<(), String>;
    fn move_entry(&mut self, id: &ObjectId, new_parent: &ObjectId) -> Result<(), String>;
    fn delete_entry(&mut self, id: &ObjectId, recursive: bool) -> Result<(), String>;
    fn add_member(&mut self, group_id: &ObjectId, member_id: &ObjectId) -> Result<(), String>;
    fn remove_member(&mut self, group_id: &ObjectId, member_id: &ObjectId) -> Result<(), String>;
    fn transfer_fsmo_role(&mut self, role_name: &str, target_dc: &str) -> Result<(), String>;
    fn raise_dfl(&mut self, new_level: &str) -> Result<(), String>;
    fn set_active_dc(&mut self, dc_name: &str) -> Result<(), String>;
    fn add_saved_query(&mut self, query: SavedQuery) -> Result<(), String>;
    fn rename_saved_query(&mut self, id: &str, new_name: &str) -> Result<(), String>;
    fn move_saved_query_folder(&mut self, id: &str, folder: Option<&str>) -> Result<(), String>;
    fn delete_saved_query(&mut self, id: &str) -> Result<(), String>;
}
