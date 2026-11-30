//! Typed outgoing ports for directory operations.

use super::contracts::{
    AdAttributes, ContainerId, DeleteMode, DirectoryError, DirectoryErrorCode, DirectoryOperation,
    DomainInfo, EffectiveAccess, Entry, EntryPatch, ObjectId, ObjectKind, SavedQuery, SearchSpec,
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
    /// Effective-access report with explicit lab-gated limitations.
    fn effective_access_report(
        &self,
        object_id: &ObjectId,
        trustee: &str,
    ) -> Result<EffectiveAccess, DirectoryError> {
        self.calculate_effective_access(object_id, trustee)
    }
    fn saved_queries(&self) -> Result<Vec<SavedQuery>, DirectoryError>;
    /// Attribute read port: returns the current wire value for `attr` on `id`.
    fn get_attribute(&self, id: &ObjectId, attr: &str) -> Result<Option<String>, DirectoryError> {
        let _ = (id, attr);
        Err(DirectoryError::new(
            DirectoryOperation::Lookup,
            DirectoryErrorCode::Unsupported,
        ))
    }
    /// Reverse-ref query: all object ids that reference `id` via `attr`.
    fn reverse_refs(&self, id: &ObjectId, attr: &str) -> Result<Vec<ObjectId>, DirectoryError> {
        let _ = (id, attr);
        Err(DirectoryError::new(
            DirectoryOperation::Find,
            DirectoryErrorCode::Unsupported,
        ))
    }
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
    fn rename_saved_query(&mut self, id: &str, new_name: &str) -> Result<(), DirectoryError>;
    fn move_saved_query_folder(
        &mut self,
        id: &str,
        folder: Option<&str>,
    ) -> Result<(), DirectoryError>;
    fn delete_saved_query(&mut self, id: &str) -> Result<(), DirectoryError>;
    /// Attribute write port: sets `attr` on `id` to `value` (wire string).
    /// A value of "" clears the attribute. Default refuses (no false-successful write).
    fn set_attribute(
        &mut self,
        id: &ObjectId,
        attr: &str,
        value: &str,
    ) -> Result<(), DirectoryError> {
        let _ = (id, attr, value);
        Err(DirectoryError::new(
            DirectoryOperation::Update,
            DirectoryErrorCode::Unsupported,
        ))
    }
}

/// Lifecycle bridge shared by every directory provider (demo and real).
///
/// The runtime needs `is_active`/`retire`/`revision` to publish legacy
/// directory changes and reject stale writes after a session retires, without
/// knowing the concrete provider type. Demo (`SessionDirectory`) and real
/// (`LdapDirectory`) providers both implement this.
pub(crate) trait DirectoryLifecycle {
    fn is_active(&self) -> bool;
    fn retire(&self);
    fn revision(&self) -> u64;
}

impl<P: DirectoryReadPort + DirectoryWritePort + DirectoryLifecycle + 'static> DirectoryLifecycle
    for std::rc::Rc<P>
{
    fn is_active(&self) -> bool {
        (**self).is_active()
    }
    fn retire(&self) {
        (**self).retire()
    }
    fn revision(&self) -> u64 {
        (**self).revision()
    }
}

impl<P: DirectoryReadPort + DirectoryWritePort + DirectoryLifecycle + 'static> DirectoryReadPort
    for std::rc::Rc<P>
{
    fn root(&self) -> Result<Entry, DirectoryError> {
        (**self).root()
    }
    fn children(&self, container: ContainerId) -> Result<Vec<Entry>, DirectoryError> {
        (**self).children(container)
    }
    fn lookup(&self, id: ObjectId) -> Result<Option<Entry>, DirectoryError> {
        (**self).lookup(id)
    }
    fn find(&self, spec: SearchSpec) -> Result<Vec<Entry>, DirectoryError> {
        (**self).find(spec)
    }
    fn domain_info(&self) -> Result<DomainInfo, DirectoryError> {
        (**self).domain_info()
    }
    fn calculate_effective_access(
        &self,
        object_id: &ObjectId,
        trustee: &str,
    ) -> Result<EffectiveAccess, DirectoryError> {
        (**self).calculate_effective_access(object_id, trustee)
    }
    fn effective_access_report(
        &self,
        object_id: &ObjectId,
        trustee: &str,
    ) -> Result<EffectiveAccess, DirectoryError> {
        (**self).effective_access_report(object_id, trustee)
    }
    fn saved_queries(&self) -> Result<Vec<SavedQuery>, DirectoryError> {
        (**self).saved_queries()
    }
}

impl<P: DirectoryReadPort + DirectoryWritePort + DirectoryLifecycle + 'static> DirectoryWritePort
    for std::rc::Rc<P>
{
    fn update(&mut self, id: ObjectId, patch: EntryPatch) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self).unwrap().update(id, patch)
    }
    fn delete(&mut self, id: ObjectId, mode: DeleteMode) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self).unwrap().delete(id, mode)
    }
    fn create_entry(
        &mut self,
        parent: &ObjectId,
        kind: ObjectKind,
        name: &str,
        attributes: AdAttributes,
    ) -> Result<ObjectId, DirectoryError> {
        std::rc::Rc::get_mut(self)
            .unwrap()
            .create_entry(parent, kind, name, attributes)
    }
    fn reset_password(
        &mut self,
        id: &ObjectId,
        new_pwd: &str,
        must_change: bool,
        unlock: bool,
    ) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self)
            .unwrap()
            .reset_password(id, new_pwd, must_change, unlock)
    }
    fn set_enabled(&mut self, id: &ObjectId, enabled: bool) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self).unwrap().set_enabled(id, enabled)
    }
    fn rename(&mut self, id: &ObjectId, new_name: &str) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self).unwrap().rename(id, new_name)
    }
    fn move_entry(&mut self, id: &ObjectId, new_parent: &ObjectId) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self)
            .unwrap()
            .move_entry(id, new_parent)
    }
    fn add_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self)
            .unwrap()
            .add_member(group_id, member_id)
    }
    fn remove_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self)
            .unwrap()
            .remove_member(group_id, member_id)
    }
    fn transfer_fsmo_role(
        &mut self,
        role_name: &str,
        target_dc: &str,
    ) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self)
            .unwrap()
            .transfer_fsmo_role(role_name, target_dc)
    }
    fn raise_dfl(&mut self, new_level: &str) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self).unwrap().raise_dfl(new_level)
    }
    fn set_active_dc(&mut self, dc_name: &str) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self).unwrap().set_active_dc(dc_name)
    }
    fn add_saved_query(&mut self, query: SavedQuery) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self).unwrap().add_saved_query(query)
    }
    fn rename_saved_query(&mut self, id: &str, new_name: &str) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self)
            .unwrap()
            .rename_saved_query(id, new_name)
    }
    fn move_saved_query_folder(
        &mut self,
        id: &str,
        folder: Option<&str>,
    ) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self)
            .unwrap()
            .move_saved_query_folder(id, folder)
    }
    fn delete_saved_query(&mut self, id: &str) -> Result<(), DirectoryError> {
        std::rc::Rc::get_mut(self).unwrap().delete_saved_query(id)
    }
}
