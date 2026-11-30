use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::{cell::RefCell, rc::Rc};

use super::{
    ContainerItem, DeleteConfirmDialog, DomainConnectionDialog, FsmoDialog, MoveDialog,
    RaiseDflDialog, RenameDialog, ResetPasswordDialog,
};
use crate::app::{
    contracts::{
        AdAttributes, DeleteMode, DirectoryError, DirectoryErrorCode, DirectoryOperation, Entry,
        EntryPatch, ObjectId, ObjectKind, SavedQuery,
    },
    operations::{
        domain::DomainChange,
        objects::{MoveError, ObjectChange, move_target},
    },
    ports::DirectoryWritePort,
};
use crate::directory::{DirectoryEditor, DirectoryReader};

// The public controllers still accept a legacy editor. Keep its exact diagnostic
// for the existing dialog while passing typed failures through the use case.
pub(super) struct LegacyWrites<'a, D> {
    directory: &'a mut D,
    message: Option<String>,
}

impl<D: crate::directory::DirectoryEditor + crate::directory::DirectoryReader> LegacyWrites<'_, D> {
    fn apply<T>(
        &mut self,
        operation: DirectoryOperation,
        apply: impl FnOnce(&mut D) -> Result<T, String>,
    ) -> Result<T, DirectoryError> {
        apply(self.directory).map_err(|message| {
            self.message = Some(message);
            DirectoryError::new(operation, DirectoryErrorCode::Unexpected)
        })
    }
}

pub(super) fn run_write<D: DirectoryEditor + DirectoryReader, T>(
    directory: &mut D,
    operation: impl FnOnce(&mut LegacyWrites<'_, D>) -> Result<T, DirectoryError>,
) -> Result<T, String> {
    let mut provider = LegacyWrites {
        directory,
        message: None,
    };
    operation(&mut provider).map_err(|_| {
        provider
            .message
            .unwrap_or_else(|| "Операция недоступна".into())
    })
}

impl<D: crate::directory::DirectoryEditor + crate::directory::DirectoryReader> DirectoryWritePort
    for LegacyWrites<'_, D>
{
    fn update(&mut self, _id: ObjectId, _patch: EntryPatch) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::Update,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn delete(&mut self, id: ObjectId, mode: DeleteMode) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::Delete, |directory| {
            directory.delete_entry(&id, mode == DeleteMode::ExplicitSubtree)
        })
    }

    fn create_entry(
        &mut self,
        parent: &ObjectId,
        kind: ObjectKind,
        name: &str,
        attributes: AdAttributes,
    ) -> Result<ObjectId, DirectoryError> {
        self.apply(DirectoryOperation::CreateEntry, |directory| {
            directory.create_entry(parent, kind, name, attributes)
        })
    }

    fn reset_password(
        &mut self,
        id: &ObjectId,
        new_pwd: &str,
        must_change: bool,
        unlock: bool,
    ) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::ResetPassword, |directory| {
            directory.reset_password(id, new_pwd, must_change, unlock)
        })
    }

    fn set_enabled(&mut self, id: &ObjectId, enabled: bool) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::SetEnabled, |directory| {
            directory.set_enabled(id, enabled)
        })
    }

    fn rename(&mut self, id: &ObjectId, new_name: &str) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::Rename, |directory| {
            directory.rename(id, new_name)
        })
    }

    fn move_entry(&mut self, id: &ObjectId, new_parent: &ObjectId) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::MoveEntry, |directory| {
            directory.move_entry(id, new_parent)
        })
    }

    fn add_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::AddMember, |directory| {
            directory.add_member(group_id, member_id)
        })
    }

    fn remove_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::RemoveMember, |directory| {
            directory.remove_member(group_id, member_id)
        })
    }

    fn transfer_fsmo_role(
        &mut self,
        role_name: &str,
        target_dc: &str,
    ) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::TransferFsmoRole, |directory| {
            directory.transfer_fsmo_role(role_name, target_dc)
        })
    }

    fn raise_dfl(&mut self, new_level: &str) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::RaiseDfl, |directory| {
            directory.raise_dfl(new_level)
        })
    }

    fn set_active_dc(&mut self, dc_name: &str) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::SetActiveDc, |directory| {
            directory.set_active_dc(dc_name)
        })
    }

    fn add_saved_query(&mut self, query: SavedQuery) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::AddSavedQuery, |directory| {
            directory.add_saved_query(query)
        })
    }

    fn rename_saved_query(&mut self, id: &str, new_name: &str) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::RenameSavedQuery, |directory| {
            directory.rename_saved_query(id, new_name)
        })
    }

    fn move_saved_query_folder(
        &mut self,
        id: &str,
        folder: Option<&str>,
    ) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::MoveSavedQueryFolder, |directory| {
            directory.move_saved_query_folder(id, folder)
        })
    }

    fn delete_saved_query(&mut self, id: &str) -> Result<(), DirectoryError> {
        self.apply(DirectoryOperation::DeleteSavedQuery, |directory| {
            directory.delete_saved_query(id)
        })
    }
}

/// Controller for the Reset Password dialog.
pub struct ResetPasswordDialogController;

impl ResetPasswordDialogController {
    pub fn show<D>(
        user_id: ObjectId,
        directory: Rc<RefCell<D>>,
        on_success: impl Fn() + 'static,
    ) -> Result<ResetPasswordDialog, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        let dialog = ResetPasswordDialog::new()?;

        if let Some(entry) = directory.borrow().lookup(&user_id) {
            dialog.set_user_display_name(entry.name.as_str().into());
            let logon = if !entry.attributes.user_principal_name.is_empty() {
                entry.attributes.user_principal_name.clone()
            } else {
                entry.attributes.sam_account_name.clone()
            };
            dialog.set_user_logon_name(logon.into());
            dialog.set_is_account_locked(entry.attributes.is_locked);
            dialog.set_unlock_account(entry.attributes.is_locked);
            dialog.set_must_change_pwd(true);
        }

        let d_handle = dialog.as_weak();
        let on_success = Rc::new(on_success);
        dialog.on_ok({
            let d = d_handle.clone();
            let dir = directory;
            let on_success = on_success.clone();
            let user_id = user_id.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let pwd = d.get_new_password().to_string();
                    let confirm = d.get_confirm_password().to_string();
                    if pwd != confirm {
                        d.set_error_message("Пароли не совпадают".into());
                        return;
                    }
                    if pwd.is_empty() {
                        d.set_error_message("Пароль не может быть пустым".into());
                        return;
                    }
                    let must_change = d.get_must_change_pwd();
                    let unlock = d.get_unlock_account();

                    let res = run_write(&mut *dir.borrow_mut(), |provider| {
                        ObjectChange::ResetPassword {
                            password: &pwd,
                            must_change,
                            unlock,
                        }
                        .submit(provider, &user_id)
                    });
                    match res {
                        Ok(_message) => {
                            let _ = d.hide();
                            on_success();
                        }
                        Err(err) => {
                            d.set_error_message(err.into());
                        }
                    }
                }
            }
        });

        dialog.on_cancel({
            let d = d_handle.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let _ = d.hide();
                }
            }
        });

        let _ = dialog.show();
        Ok(dialog)
    }
}

/// Controller for Move object dialog with container tree selection.
pub struct MoveDialogController;

impl MoveDialogController {
    pub fn show<D>(
        object_id: ObjectId,
        directory: Rc<RefCell<D>>,
        on_success: impl Fn() + 'static,
    ) -> Result<MoveDialog, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        let dialog = MoveDialog::new()?;

        let mut current_parent_id = None;
        if let Some(entry) = directory.borrow().lookup(&object_id) {
            dialog.set_object_name(entry.name.as_str().into());
            current_parent_id = entry.parent.clone();
            if let Some(parent_id) = &entry.parent {
                if let Some(p) = directory.borrow().lookup(parent_id) {
                    dialog.set_current_container(p.name.as_str().into());
                }
            }
        }

        // Build list of all container entries
        let mut containers = Vec::new();
        let root = directory.borrow().root();
        Self::collect_containers(&*directory.borrow(), &root, 0, "", &mut containers);

        let model = Rc::new(VecModel::<ContainerItem>::from(
            containers
                .into_iter()
                .map(|(entry, depth, path)| ContainerItem {
                    id: entry.id.as_str().into(),
                    name: entry.name.as_str().into(),
                    path: path.into(),
                    depth: depth as i32,
                    is_selected: false,
                })
                .collect::<Vec<_>>(),
        ));

        dialog.set_containers(ModelRc::from(model));

        let d_handle = dialog.as_weak();
        dialog.on_container_selected({
            let d = d_handle.clone();
            move |target_id| {
                if let Some(d) = d.upgrade() {
                    d.set_selected_target_id(target_id);
                    d.set_error_message("".into());
                }
            }
        });

        let on_success = Rc::new(on_success);
        dialog.on_ok({
            let d = d_handle.clone();
            let dir = directory;
            let on_success = on_success.clone();
            let object_id = object_id.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let target = d.get_selected_target_id();
                    let target = match move_target(
                        target.as_str(),
                        current_parent_id.as_ref(),
                        &object_id,
                    ) {
                        Ok(target) => target,
                        Err(error) => {
                            d.set_error_message(
                                match error {
                                    MoveError::MissingTarget => "Выберите целевой контейнер",
                                    MoveError::SameContainer => {
                                        "Объект уже находится в этом контейнере"
                                    }
                                    MoveError::SelfTarget => {
                                        "Нельзя переместить контейнер сам в себя"
                                    }
                                }
                                .into(),
                            );
                            return;
                        }
                    };
                    let res = run_write(&mut *dir.borrow_mut(), |provider| {
                        ObjectChange::Move(&target).submit(provider, &object_id)
                    });
                    match res {
                        Ok(_message) => {
                            let _ = d.hide();
                            on_success();
                        }
                        Err(err) => {
                            d.set_error_message(err.into());
                        }
                    }
                }
            }
        });

        dialog.on_cancel({
            let d = d_handle.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let _ = d.hide();
                }
            }
        });

        let _ = dialog.show();
        Ok(dialog)
    }

    fn collect_containers<D: DirectoryReader>(
        dir: &D,
        entry: &Entry,
        depth: usize,
        current_path: &str,
        result: &mut Vec<(Entry, usize, String)>,
    ) {
        if entry.kind.is_container() {
            let path = if current_path.is_empty() {
                entry.name.clone()
            } else {
                format!("{}/{}", current_path, entry.name)
            };
            result.push((entry.clone(), depth, path.clone()));

            for child in dir.children(&entry.id) {
                if child.kind.is_container() {
                    Self::collect_containers(dir, &child, depth + 1, &path, result);
                }
            }
        }
    }
}

/// Controller for Rename object dialog.
pub struct RenameDialogController;

impl RenameDialogController {
    pub fn show<D>(
        object_id: ObjectId,
        directory: Rc<RefCell<D>>,
        on_success: impl Fn() + 'static,
    ) -> Result<RenameDialog, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        let dialog = RenameDialog::new()?;

        if let Some(entry) = directory.borrow().lookup(&object_id) {
            dialog.set_current_name(entry.name.as_str().into());
            dialog.set_new_name(entry.name.as_str().into());
        }

        let d_handle = dialog.as_weak();
        let on_success = Rc::new(on_success);
        dialog.on_ok({
            let d = d_handle.clone();
            let dir = directory;
            let on_success = on_success.clone();
            let object_id = object_id.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let new_name = d.get_new_name().trim().to_string();
                    if new_name.is_empty() {
                        d.set_error_message("Имя не может быть пустым".into());
                        return;
                    }
                    if new_name == d.get_current_name().as_str() {
                        let _ = d.hide();
                        return;
                    }

                    let res = run_write(&mut *dir.borrow_mut(), |provider| {
                        ObjectChange::Rename(&new_name).submit(provider, &object_id)
                    });
                    match res {
                        Ok(_message) => {
                            let _ = d.hide();
                            on_success();
                        }
                        Err(err) => {
                            d.set_error_message(err.into());
                        }
                    }
                }
            }
        });

        dialog.on_cancel({
            let d = d_handle.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let _ = d.hide();
                }
            }
        });

        let _ = dialog.show();
        Ok(dialog)
    }
}

/// Controller for Delete Confirmation dialog.
pub struct DeleteConfirmDialogController;

impl DeleteConfirmDialogController {
    pub fn show<D>(
        object_id: ObjectId,
        directory: Rc<RefCell<D>>,
        on_success: impl Fn() + 'static,
    ) -> Result<DeleteConfirmDialog, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        let dialog = DeleteConfirmDialog::new()?;

        if let Some(entry) = directory.borrow().lookup(&object_id) {
            dialog.set_object_name(entry.name.as_str().into());
            dialog.set_object_kind(entry.kind.display_name().into());
            dialog.set_is_protected(entry.attributes.protect_from_accidental_deletion);
            // Every dangerous confirm dialog must name the target object.
            dialog.set_warning_message(
                format!(
                    "Удалить объект '{}' ({})?",
                    entry.name,
                    entry.kind.display_name()
                )
                .into(),
            );
            let has_children = !directory.borrow().children(&object_id).is_empty();
            dialog.set_has_children(has_children);
        }

        let d_handle = dialog.as_weak();
        let on_success = Rc::new(on_success);
        dialog.on_confirm({
            let d = d_handle.clone();
            let dir = directory;
            let on_success = on_success.clone();
            let object_id = object_id.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    if d.get_is_protected() {
                        d.set_warning_message(
                            "Объект защищен от случайного удаления. Удаление невозможно.".into(),
                        );
                        return;
                    }
                    let mode = if d.get_recursive() {
                        DeleteMode::ExplicitSubtree
                    } else {
                        DeleteMode::ObjectOnly
                    };
                    let res = run_write(&mut *dir.borrow_mut(), |provider| {
                        ObjectChange::Delete(mode).submit(provider, &object_id)
                    });
                    match res {
                        Ok(_message) => {
                            let _ = d.hide();
                            on_success();
                        }
                        Err(err) => {
                            d.set_warning_message(err.into());
                        }
                    }
                }
            }
        });

        dialog.on_cancel({
            let d = d_handle.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let _ = d.hide();
                }
            }
        });

        let _ = dialog.show();
        Ok(dialog)
    }
}

/// Controller for Operations Masters (FSMO) dialog.
pub struct FsmoDialogController;

impl FsmoDialogController {
    pub fn show<D>(
        directory: Rc<RefCell<D>>,
        on_success: impl Fn() + 'static,
    ) -> Result<FsmoDialog, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        let dialog = FsmoDialog::new()?;

        {
            let dir = directory.borrow();
            let info = dir.domain_info();
            dialog.set_rid_master(info.fsmo.rid_master.into());
            dialog.set_pdc_emulator(info.fsmo.pdc_emulator.into());
            dialog.set_infrastructure_master(info.fsmo.infrastructure_master.into());
            dialog.set_active_dc(info.active_dc.into());
        }

        let d_handle = dialog.as_weak();
        let on_success = Rc::new(on_success);
        dialog.on_transfer_role({
            let d = d_handle.clone();
            let dir = directory;
            let on_success = on_success.clone();
            move |role_name| {
                if let Some(d) = d.upgrade() {
                    let target_dc = d.get_active_dc().to_string();
                    let res = run_write(&mut *dir.borrow_mut(), |provider| {
                        let confirm = match role_name.as_str() {
                            "rid_master" => "RID Master",
                            "pdc_emulator" => "PDC Emulator",
                            "infrastructure_master" => "Infrastructure Master",
                            _ => role_name.as_str(),
                        };
                        DomainChange::TransferRole {
                            role: role_name.as_str(),
                            target: &target_dc,
                        }
                        .submit(provider, confirm)
                    });
                    match res {
                        Ok(_message) => {
                            let info = dir.borrow().domain_info();
                            d.set_rid_master(info.fsmo.rid_master.into());
                            d.set_pdc_emulator(info.fsmo.pdc_emulator.into());
                            d.set_infrastructure_master(info.fsmo.infrastructure_master.into());
                            d.set_status_error(false);
                            d.set_status_message(
                                format!("Роль '{}' успешно передана на {}", role_name, target_dc)
                                    .into(),
                            );
                            on_success();
                        }
                        Err(err) => {
                            d.set_status_error(true);
                            d.set_status_message(format!("Ошибка: {}", err).into());
                        }
                    }
                }
            }
        });

        dialog.on_close_dialog({
            let d = d_handle.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let _ = d.hide();
                }
            }
        });

        let _ = dialog.show();
        Ok(dialog)
    }
}

pub(crate) fn domain_connection<D: DirectoryReader + DirectoryEditor + 'static>(
    directory: Rc<RefCell<D>>,
    choose_controller: bool,
    on_change: impl Fn() + 'static,
) -> Result<DomainConnectionDialog, slint::PlatformError> {
    let dialog = DomainConnectionDialog::new()?;
    let info = directory.borrow().domain_info();
    dialog.set_choose_controller(choose_controller);
    dialog.set_domain_name(info.domain_name.into());
    if choose_controller {
        let selected_index = info
            .domain_controllers
            .iter()
            .position(|name| *name == info.active_dc)
            .map_or(-1, |index| index as i32);
        let controllers: Vec<slint::SharedString> = info
            .domain_controllers
            .into_iter()
            .map(Into::into)
            .collect();
        dialog.set_controllers(Rc::new(VecModel::from(controllers)).into());
        dialog.set_selected_index(selected_index);
        dialog.set_active_dc(info.active_dc.into());
        dialog.on_connect({
            let dialog = dialog.as_weak();
            move |name| {
                let Some(dialog) = dialog.upgrade() else {
                    return;
                };
                let result = directory.borrow_mut().set_active_dc(name.as_str());
                match result {
                    Ok(()) => {
                        on_change();
                        let _ = dialog.hide();
                    }
                    Err(error) => dialog.set_error_message(error.into()),
                }
            }
        });
    }
    dialog.on_close_dialog({
        let dialog = dialog.as_weak();
        move || {
            if let Some(dialog) = dialog.upgrade() {
                let _ = dialog.hide();
            }
        }
    });
    Ok(dialog)
}

/// Controller for Raise Domain Functional Level dialog.
pub struct RaiseDflDialogController;

impl RaiseDflDialogController {
    pub fn show<D>(
        directory: Rc<RefCell<D>>,
        on_success: impl Fn() + 'static,
    ) -> Result<RaiseDflDialog, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        let dialog = RaiseDflDialog::new()?;

        {
            let dir = directory.borrow();
            let info = dir.domain_info();
            dialog.set_domain_name(info.domain_name.into());
            dialog.set_current_level(info.dfl.into());
        }

        let d_handle = dialog.as_weak();
        let on_success = Rc::new(on_success);
        dialog.on_raise_level({
            let d = d_handle.clone();
            let dir = directory;
            let on_success = on_success.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let idx = d.get_selected_level_index();
                    let levels = d.get_available_levels();
                    if let Some(level) = levels.row_data(idx as usize) {
                        let res = run_write(&mut *dir.borrow_mut(), |provider| {
                            DomainChange::RaiseLevel(level.as_str()).submit(provider, "")
                        });
                        match res {
                            Ok(_message) => {
                                d.set_current_level(level);
                                d.set_status_message(
                                    "Функциональный уровень домена успешно повышен.".into(),
                                );
                                on_success();
                            }
                            Err(err) => {
                                d.set_error_message(err.into());
                            }
                        }
                    }
                }
            }
        });

        dialog.on_cancel({
            let d = d_handle.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let _ = d.hide();
                }
            }
        });

        let _ = dialog.show();
        Ok(dialog)
    }
}
