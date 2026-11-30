//! Shared storage for the typed ports and the legacy controllers of one demo session.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use crate::{
    app::{
        contracts::{
            ContainerId, DeleteMode, DirectoryError, DirectoryErrorCode, DirectoryOperation,
            EntryPatch, SearchSpec,
        },
        ports::{DirectoryLifecycle, DirectoryReadPort, DirectoryWritePort},
    },
    directory_contracts::{DirectoryEditor, DirectoryReader},
    domain::{AdAttributes, DomainInfo, EffectiveAccess, Entry, ObjectId, ObjectKind, SavedQuery},
};

use super::DemoDirectory;

struct SharedDirectory {
    provider: RefCell<DemoDirectory>,
    revision: Cell<u64>,
    active: Cell<bool>,
    #[cfg(test)]
    write_calls: Cell<usize>,
}

#[derive(Clone)]
pub(crate) struct SessionDirectory(Rc<SharedDirectory>);

impl SessionDirectory {
    pub(crate) fn new() -> Self {
        Self(Rc::new(SharedDirectory {
            provider: RefCell::new(DemoDirectory::new()),
            revision: Cell::new(0),
            active: Cell::new(true),
            #[cfg(test)]
            write_calls: Cell::new(0),
        }))
    }

    pub(crate) fn revision(&self) -> u64 {
        self.0.revision.get()
    }

    pub(crate) fn is_active(&self) -> bool {
        self.0.active.get()
    }

    pub(crate) fn retire(&self) {
        self.0.active.set(false);
    }

    #[cfg(test)]
    pub(crate) fn write_calls(&self) -> usize {
        self.0.write_calls.get()
    }

    fn read<T>(&self, operation: impl FnOnce(&DemoDirectory) -> T) -> T {
        operation(&self.0.provider.borrow())
    }

    fn mutation<T, E>(
        &self,
        operation: impl FnOnce(&mut DemoDirectory) -> Result<T, E>,
    ) -> Result<T, E> {
        #[cfg(test)]
        self.0.write_calls.set(self.0.write_calls.get() + 1);
        let result = operation(&mut self.0.provider.borrow_mut());
        if result.is_ok() {
            self.0.revision.set(self.revision() + 1);
        }
        result
    }

    fn write_legacy<T>(
        &self,
        operation: impl FnOnce(&mut DemoDirectory) -> Result<T, String>,
    ) -> Result<T, String> {
        if !self.0.active.get() {
            return Err("Демосеанс завершён".into());
        }
        self.mutation(operation)
    }

    fn write_legacy_checked<T>(
        &self,
        operation: impl FnOnce(&mut DemoDirectory) -> Result<T, String>,
    ) -> Result<T, String> {
        if !self.is_active() {
            return Err("Демосеанс завершён".into());
        }
        self.mutation(operation)
    }

    fn write<T>(
        &self,
        kind: DirectoryOperation,
        operation: impl FnOnce(&mut DemoDirectory) -> Result<T, DirectoryError>,
    ) -> Result<T, DirectoryError> {
        if !self.is_active() {
            return Err(DirectoryError::new(kind, DirectoryErrorCode::Unavailable));
        }
        self.mutation(operation)
    }
}

impl DirectoryReader for SessionDirectory {
    fn root(&self) -> Entry {
        self.read(DirectoryReader::root)
    }

    fn lookup(&self, id: &ObjectId) -> Option<Entry> {
        self.read(|provider| DirectoryReader::lookup(provider, id))
    }

    fn children(&self, container: &ObjectId) -> Vec<Entry> {
        self.read(|provider| DirectoryReader::children(provider, container))
    }

    fn search(&self, query: &str) -> Vec<Entry> {
        self.read(|provider| DirectoryReader::search(provider, query))
    }

    fn evaluate_query(&self, root: &ObjectId, subtree: bool, ldap_filter: &str) -> Vec<Entry> {
        self.read(|provider| DirectoryReader::evaluate_query(provider, root, subtree, ldap_filter))
    }

    fn domain_info(&self) -> DomainInfo {
        self.read(DirectoryReader::domain_info)
    }

    fn calculate_effective_access(&self, object_id: &ObjectId, trustee: &str) -> EffectiveAccess {
        self.read(|provider| {
            DirectoryReader::calculate_effective_access(provider, object_id, trustee)
        })
    }

    fn saved_queries(&self) -> Vec<SavedQuery> {
        self.read(DirectoryReader::saved_queries)
    }
}

impl DirectoryEditor for SessionDirectory {
    fn describe(&mut self, id: &ObjectId, description: String) -> Result<(), String> {
        if !self.0.active.get() {
            return Err("Демосеанс завершён".into());
        }
        self.write_legacy(|provider| DirectoryEditor::describe(provider, id, description))
    }

    fn create_entry(
        &mut self,
        parent: &ObjectId,
        kind: ObjectKind,
        name: &str,
        attributes: AdAttributes,
    ) -> Result<ObjectId, String> {
        self.write_legacy(|provider| {
            DirectoryEditor::create_entry(provider, parent, kind, name, attributes)
        })
    }

    fn update_attributes(&mut self, id: &ObjectId, attributes: AdAttributes) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::update_attributes(provider, id, attributes))
    }

    fn reset_password(
        &mut self,
        id: &ObjectId,
        new_pwd: &str,
        must_change: bool,
        unlock: bool,
    ) -> Result<(), String> {
        self.write_legacy(|provider| {
            DirectoryEditor::reset_password(provider, id, new_pwd, must_change, unlock)
        })
    }

    fn set_enabled(&mut self, id: &ObjectId, enabled: bool) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::set_enabled(provider, id, enabled))
    }

    fn rename(&mut self, id: &ObjectId, new_name: &str) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::rename(provider, id, new_name))
    }

    fn move_entry(&mut self, id: &ObjectId, new_parent: &ObjectId) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::move_entry(provider, id, new_parent))
    }

    fn delete_entry(&mut self, id: &ObjectId, recursive: bool) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::delete_entry(provider, id, recursive))
    }

    fn add_member(&mut self, group_id: &ObjectId, member_id: &ObjectId) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::add_member(provider, group_id, member_id))
    }

    fn remove_member(&mut self, group_id: &ObjectId, member_id: &ObjectId) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::remove_member(provider, group_id, member_id))
    }

    fn transfer_fsmo_role(&mut self, role_name: &str, target_dc: &str) -> Result<(), String> {
        self.write_legacy(|provider| {
            DirectoryEditor::transfer_fsmo_role(provider, role_name, target_dc)
        })
    }

    fn raise_dfl(&mut self, new_level: &str) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::raise_dfl(provider, new_level))
    }

    fn set_active_dc(&mut self, dc_name: &str) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::set_active_dc(provider, dc_name))
    }

    fn add_saved_query(&mut self, query: SavedQuery) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::add_saved_query(provider, query))
    }

    fn rename_saved_query(&mut self, id: &str, new_name: &str) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::rename_saved_query(provider, id, new_name))
    }

    fn move_saved_query_folder(&mut self, id: &str, folder: Option<&str>) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::move_saved_query_folder(provider, id, folder))
    }

    fn delete_saved_query(&mut self, id: &str) -> Result<(), String> {
        self.write_legacy(|provider| DirectoryEditor::delete_saved_query(provider, id))
    }
}

impl DirectoryLifecycle for SessionDirectory {
    fn is_active(&self) -> bool {
        self.is_active()
    }
    fn retire(&self) {
        self.retire()
    }
    fn revision(&self) -> u64 {
        self.revision()
    }
}

impl DirectoryReadPort for SessionDirectory {
    fn root(&self) -> Result<Entry, DirectoryError> {
        self.read(DirectoryReadPort::root)
    }

    fn children(&self, container: ContainerId) -> Result<Vec<Entry>, DirectoryError> {
        self.read(|provider| DirectoryReadPort::children(provider, container))
    }

    fn lookup(&self, id: ObjectId) -> Result<Option<Entry>, DirectoryError> {
        self.read(|provider| DirectoryReadPort::lookup(provider, id))
    }

    fn find(&self, spec: SearchSpec) -> Result<Vec<Entry>, DirectoryError> {
        self.read(|provider| DirectoryReadPort::find(provider, spec))
    }

    fn domain_info(&self) -> Result<DomainInfo, DirectoryError> {
        self.read(DirectoryReadPort::domain_info)
    }

    fn calculate_effective_access(
        &self,
        object_id: &ObjectId,
        trustee: &str,
    ) -> Result<EffectiveAccess, DirectoryError> {
        self.read(|provider| {
            DirectoryReadPort::calculate_effective_access(provider, object_id, trustee)
        })
    }

    fn saved_queries(&self) -> Result<Vec<SavedQuery>, DirectoryError> {
        self.read(DirectoryReadPort::saved_queries)
    }
}

impl DirectoryWritePort for SessionDirectory {
    fn update(&mut self, id: ObjectId, patch: EntryPatch) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::Update, |provider| {
            DirectoryWritePort::update(provider, id, patch)
        })
    }

    fn delete(&mut self, id: ObjectId, mode: DeleteMode) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::Delete, |provider| {
            DirectoryWritePort::delete(provider, id, mode)
        })
    }

    fn create_entry(
        &mut self,
        parent: &ObjectId,
        kind: ObjectKind,
        name: &str,
        attributes: AdAttributes,
    ) -> Result<ObjectId, DirectoryError> {
        self.write(DirectoryOperation::CreateEntry, |provider| {
            DirectoryWritePort::create_entry(provider, parent, kind, name, attributes)
        })
    }

    fn reset_password(
        &mut self,
        id: &ObjectId,
        new_pwd: &str,
        must_change: bool,
        unlock: bool,
    ) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::ResetPassword, |provider| {
            DirectoryWritePort::reset_password(provider, id, new_pwd, must_change, unlock)
        })
    }

    fn set_enabled(&mut self, id: &ObjectId, enabled: bool) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::SetEnabled, |provider| {
            DirectoryWritePort::set_enabled(provider, id, enabled)
        })
    }

    fn rename(&mut self, id: &ObjectId, new_name: &str) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::Rename, |provider| {
            DirectoryWritePort::rename(provider, id, new_name)
        })
    }

    fn move_entry(&mut self, id: &ObjectId, new_parent: &ObjectId) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::MoveEntry, |provider| {
            DirectoryWritePort::move_entry(provider, id, new_parent)
        })
    }

    fn add_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::AddMember, |provider| {
            DirectoryWritePort::add_member(provider, group_id, member_id)
        })
    }

    fn remove_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::RemoveMember, |provider| {
            DirectoryWritePort::remove_member(provider, group_id, member_id)
        })
    }

    fn transfer_fsmo_role(
        &mut self,
        role_name: &str,
        target_dc: &str,
    ) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::TransferFsmoRole, |provider| {
            DirectoryWritePort::transfer_fsmo_role(provider, role_name, target_dc)
        })
    }

    fn raise_dfl(&mut self, new_level: &str) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::RaiseDfl, |provider| {
            DirectoryWritePort::raise_dfl(provider, new_level)
        })
    }

    fn set_active_dc(&mut self, dc_name: &str) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::SetActiveDc, |provider| {
            DirectoryWritePort::set_active_dc(provider, dc_name)
        })
    }

    fn add_saved_query(&mut self, query: SavedQuery) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::AddSavedQuery, |provider| {
            DirectoryWritePort::add_saved_query(provider, query)
        })
    }

    fn rename_saved_query(&mut self, id: &str, new_name: &str) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::RenameSavedQuery, |provider| {
            DirectoryWritePort::rename_saved_query(provider, id, new_name)
        })
    }

    fn move_saved_query_folder(
        &mut self,
        id: &str,
        folder: Option<&str>,
    ) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::MoveSavedQueryFolder, |provider| {
            DirectoryWritePort::move_saved_query_folder(provider, id, folder)
        })
    }

    fn delete_saved_query(&mut self, id: &str) -> Result<(), DirectoryError> {
        self.write(DirectoryOperation::DeleteSavedQuery, |provider| {
            DirectoryWritePort::delete_saved_query(provider, id)
        })
    }
}
