use super::actions::run_write;
use super::{ObjectPickerDialog, ObjectPickerDialogController};
use crate::app::{
    contracts::WindowId,
    operations::{
        domain::{delegation_choices, delegation_next_step},
        wizards::{CreateObject, UserStepError, next_user_step},
    },
};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::{
    cell::RefCell,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use super::{
    DelegateItem, DelegationWizard, NewComputerDialog, NewGroupDialog, NewOuDialog, NewUserWizard,
};
use crate::directory::{
    AdAttributes, DirectoryEditor, DirectoryReader, GroupScope, GroupType, ObjectId, ObjectKind,
};

/// Controller for creating a new user through the 3-step NewUserWizard.
pub struct NewUserWizardController;

impl NewUserWizardController {
    pub fn show<D>(
        parent_id: ObjectId,
        parent_name: &str,
        directory: Rc<RefCell<D>>,
        on_success: impl Fn(ObjectId) + 'static,
    ) -> Result<NewUserWizard, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        let wizard = NewUserWizard::new()?;
        wizard.set_target_container_name(parent_name.into());
        wizard.set_current_step(1);
        wizard.set_domain_suffix("@vetka.example".into());
        wizard.set_pre_win2000_domain("VETKA\\".into());

        let w_handle = wizard.as_weak();
        wizard.on_name_changed({
            let w = w_handle.clone();
            move || {
                if let Some(w) = w.upgrade() {
                    let first = w.get_first_name().trim().to_string();
                    let last = w.get_last_name().trim().to_string();
                    let full = w.get_full_name().trim().to_string();
                    if full.is_empty() || full == first || full == last {
                        let combined = if !last.is_empty() && !first.is_empty() {
                            format!("{} {}", last, first)
                        } else if !last.is_empty() {
                            last
                        } else {
                            first
                        };
                        w.set_full_name(combined.into());
                    }
                    let logon = w.get_logon_name().trim().to_string();
                    if w.get_pre_win2000_name().trim().is_empty()
                        || w.get_pre_win2000_name() == logon
                    {
                        w.set_pre_win2000_name(logon.into());
                    }
                }
            }
        });

        wizard.on_next_step({
            let w = w_handle.clone();
            move || {
                if let Some(w) = w.upgrade() {
                    w.set_error_message("".into());
                    let step = w.get_current_step();
                    let logon = w.get_logon_name();
                    let name = w.get_full_name();
                    let passwords_match = step != 2 || w.get_password() == w.get_confirm_password();
                    match next_user_step(step, logon.as_str(), name.as_str(), passwords_match) {
                        Ok(next) => w.set_current_step(next),
                        Err(error) => w.set_error_message(
                            match error {
                                UserStepError::MissingLogon => {
                                    "Укажите имя входа пользователя (UPN)"
                                }
                                UserStepError::MissingDisplayName => {
                                    "Укажите полное отображаемое имя"
                                }
                                UserStepError::PasswordMismatch => "Введенные пароли не совпадают",
                            }
                            .into(),
                        ),
                    }
                }
            }
        });

        wizard.on_prev_step({
            let w = w_handle.clone();
            move || {
                if let Some(w) = w.upgrade() {
                    let step = w.get_current_step();
                    if step > 1 {
                        w.set_error_message("".into());
                        w.set_current_step(step - 1);
                    }
                }
            }
        });

        let on_success = Rc::new(on_success);
        wizard.on_finish({
            let w = w_handle.clone();
            let dir = directory;
            let on_success = on_success.clone();
            let parent_id = parent_id.clone();
            move || {
                if let Some(w) = w.upgrade() {
                    let full_name = w.get_full_name().trim().to_string();
                    let logon = w.get_logon_name().trim().to_string();
                    let pre_2000 = w.get_pre_win2000_name().trim().to_string();
                    let domain_suffix = w.get_domain_suffix().to_string();
                    let upn = format!("{}{}", logon, domain_suffix);
                    let sam = if pre_2000.is_empty() {
                        logon.clone()
                    } else {
                        pre_2000
                    };

                    let attrs = AdAttributes {
                        display_name: full_name.clone(),
                        sam_account_name: sam,
                        user_principal_name: upn,
                        first_name: w.get_first_name().trim().to_string(),
                        last_name: w.get_last_name().trim().to_string(),
                        initials: w.get_initials().trim().to_string(),
                        must_change_pwd: w.get_must_change_pwd(),
                        cannot_change_pwd: w.get_cannot_change_pwd(),
                        pwd_never_expires: w.get_pwd_never_expires(),
                        is_disabled: w.get_is_disabled(),
                        ..Default::default()
                    };

                    let request = CreateObject {
                        kind: ObjectKind::User,
                        name: full_name,
                        attributes: attrs,
                    };
                    let res = run_write(&mut *dir.borrow_mut(), |provider| {
                        request.submit(provider, &parent_id)
                    });
                    match res {
                        Ok(new_id) => {
                            let _ = w.hide();
                            on_success(new_id);
                        }
                        Err(err) => {
                            w.set_error_message(err.into());
                        }
                    }
                }
            }
        });

        wizard.on_cancel({
            let w = w_handle.clone();
            move || {
                if let Some(w) = w.upgrade() {
                    let _ = w.hide();
                }
            }
        });

        let _ = wizard.show();
        Ok(wizard)
    }
}

/// Controller for creating a new group.
pub struct NewGroupDialogController;

impl NewGroupDialogController {
    pub fn show<D>(
        parent_id: ObjectId,
        parent_name: &str,
        directory: Rc<RefCell<D>>,
        on_success: impl Fn(ObjectId) + 'static,
    ) -> Result<NewGroupDialog, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        let dialog = NewGroupDialog::new()?;
        dialog.set_target_container_name(parent_name.into());
        dialog.set_group_scope(1); // Global
        dialog.set_group_type(0); // Security

        let d_handle = dialog.as_weak();
        dialog.on_name_changed({
            let d = d_handle.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let name = d.get_group_name().trim().to_string();
                    if d.get_pre_win2000_name().trim().is_empty()
                        || d.get_pre_win2000_name() == name
                    {
                        d.set_pre_win2000_name(name.into());
                    }
                }
            }
        });

        let on_success = Rc::new(on_success);
        dialog.on_ok({
            let d = d_handle.clone();
            let dir = directory;
            let on_success = on_success.clone();
            let parent_id = parent_id.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let name = d.get_group_name().trim().to_string();
                    if name.is_empty() {
                        d.set_error_message("Имя группы не может быть пустым".into());
                        return;
                    }
                    let sam = d.get_pre_win2000_name().trim().to_string();
                    let sam = if sam.is_empty() { name.clone() } else { sam };
                    let desc = d.get_description().trim().to_string();

                    let scope = match d.get_group_scope() {
                        0 => GroupScope::DomainLocal,
                        2 => GroupScope::Universal,
                        _ => GroupScope::Global,
                    };

                    let g_type = match d.get_group_type() {
                        1 => GroupType::Distribution,
                        _ => GroupType::Security,
                    };

                    let attrs = AdAttributes {
                        display_name: name.clone(),
                        sam_account_name: sam,
                        description: desc,
                        group_scope: scope,
                        group_type: g_type,
                        ..Default::default()
                    };

                    let request = CreateObject {
                        kind: ObjectKind::Group,
                        name: name,
                        attributes: attrs,
                    };
                    let res = run_write(&mut *dir.borrow_mut(), |provider| {
                        request.submit(provider, &parent_id)
                    });
                    match res {
                        Ok(new_id) => {
                            let _ = d.hide();
                            on_success(new_id);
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

/// Controller for creating a new Organizational Unit.
pub struct NewOuDialogController;

impl NewOuDialogController {
    pub fn show<D>(
        parent_id: ObjectId,
        parent_name: &str,
        directory: Rc<RefCell<D>>,
        on_success: impl Fn(ObjectId) + 'static,
    ) -> Result<NewOuDialog, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        let dialog = NewOuDialog::new()?;
        dialog.set_target_container_name(parent_name.into());
        dialog.set_protect_accidental_deletion(true);

        let d_handle = dialog.as_weak();
        let on_success = Rc::new(on_success);
        dialog.on_ok({
            let d = d_handle.clone();
            let dir = directory;
            let on_success = on_success.clone();
            let parent_id = parent_id.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let name = d.get_ou_name().trim().to_string();
                    if name.is_empty() {
                        d.set_error_message("Имя подразделения не может быть пустым".into());
                        return;
                    }
                    let desc = d.get_description().trim().to_string();
                    let protect = d.get_protect_accidental_deletion();

                    let attrs = AdAttributes {
                        display_name: name.clone(),
                        description: desc,
                        protect_from_accidental_deletion: protect,
                        ..Default::default()
                    };

                    let request = CreateObject {
                        kind: ObjectKind::Unit,
                        name: name,
                        attributes: attrs,
                    };
                    let res = run_write(&mut *dir.borrow_mut(), |provider| {
                        request.submit(provider, &parent_id)
                    });
                    match res {
                        Ok(new_id) => {
                            let _ = d.hide();
                            on_success(new_id);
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

/// Controller for creating a new computer object.
pub struct NewComputerDialogController;

impl NewComputerDialogController {
    pub fn show<D>(
        parent_id: ObjectId,
        parent_name: &str,
        directory: Rc<RefCell<D>>,
        on_success: impl Fn(ObjectId) + 'static,
    ) -> Result<NewComputerDialog, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        let dialog = NewComputerDialog::new()?;
        dialog.set_target_container_name(parent_name.into());

        let d_handle = dialog.as_weak();
        dialog.on_name_changed({
            let d = d_handle.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let name = d.get_computer_name().trim().to_string();
                    let sam = if name.ends_with('$') {
                        name
                    } else {
                        format!("{}$", name)
                    };
                    d.set_pre_win2000_name(sam.into());
                }
            }
        });

        let on_success = Rc::new(on_success);
        dialog.on_ok({
            let d = d_handle.clone();
            let dir = directory;
            let on_success = on_success.clone();
            let parent_id = parent_id.clone();
            move || {
                if let Some(d) = d.upgrade() {
                    let name = d.get_computer_name().trim().to_string();
                    if name.is_empty() {
                        d.set_error_message("Имя компьютера не может быть пустым".into());
                        return;
                    }
                    let sam = d.get_pre_win2000_name().trim().to_string();
                    let sam = if sam.is_empty() {
                        format!("{}$", name)
                    } else {
                        sam
                    };
                    let desc = d.get_description().trim().to_string();
                    let dns_name = format!("{}.vetka.example", name.to_lowercase());

                    let attrs = AdAttributes {
                        display_name: name.clone(),
                        sam_account_name: sam,
                        dns_host_name: dns_name,
                        description: desc,
                        ..Default::default()
                    };

                    let request = CreateObject {
                        kind: ObjectKind::Computer,
                        name: name,
                        attributes: attrs,
                    };
                    let res = run_write(&mut *dir.borrow_mut(), |provider| {
                        request.submit(provider, &parent_id)
                    });
                    match res {
                        Ok(new_id) => {
                            let _ = d.hide();
                            on_success(new_id);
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

/// Controller for Delegation of Control Wizard.
pub struct DelegationWizardController;

impl DelegationWizardController {
    pub fn show<D>(
        target_container_id: ObjectId,
        target_container_name: &str,
        directory: Rc<RefCell<D>>,
        on_success: impl Fn() + 'static,
    ) -> Result<DelegationWizard, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        static NEXT_ORIGIN: AtomicU64 = AtomicU64::new(1);
        let origin = WindowId(NEXT_ORIGIN.fetch_add(1, Ordering::Relaxed));
        Self::show_at_origin(
            origin,
            target_container_id,
            target_container_name,
            directory,
            on_success,
        )
    }

    pub(crate) fn show_at_origin<D>(
        origin: WindowId,
        _target_container_id: ObjectId,
        target_container_name: &str,
        directory: Rc<RefCell<D>>,
        on_success: impl Fn() + 'static,
    ) -> Result<DelegationWizard, slint::PlatformError>
    where
        D: DirectoryEditor + DirectoryReader + 'static,
    {
        let wizard = DelegationWizard::new()?;
        wizard.set_target_container_name(target_container_name.into());
        wizard.set_current_step(1);

        let delegates_model = Rc::new(VecModel::<DelegateItem>::default());
        wizard.set_delegates(ModelRc::from(delegates_model.clone()));

        let w_handle = wizard.as_weak();
        let picker = Rc::new(RefCell::new(None::<ObjectPickerDialog>));
        wizard.on_next_step({
            let w = w_handle.clone();
            let delegates = delegates_model.clone();
            move || {
                if let Some(w) = w.upgrade() {
                    w.set_current_step(delegation_next_step(
                        w.get_current_step(),
                        delegates.row_count() > 0,
                    ));
                }
            }
        });

        wizard.on_prev_step({
            let w = w_handle.clone();
            move || {
                if let Some(w) = w.upgrade() {
                    let step = w.get_current_step();
                    if step > 1 {
                        w.set_current_step(step - 1);
                    }
                }
            }
        });

        wizard.on_add_delegate({
            let delegates = delegates_model.clone();
            let active_picker = picker.clone();
            let w = w_handle.clone();
            move || {
                if active_picker
                    .borrow()
                    .as_ref()
                    .is_some_and(|picker| picker.window().is_visible())
                {
                    return;
                }
                let selected =
                    ObjectPickerDialogController::show_for_origin(directory.clone(), origin, {
                        let directory = directory.clone();
                        let delegates = delegates.clone();
                        let w = w.clone();
                        move |result| {
                            if !w
                                .upgrade()
                                .is_some_and(|wizard| wizard.window().is_visible())
                            {
                                return;
                            }
                            let Some(ids) = delegation_choices(origin, result) else {
                                return;
                            };
                            for id in ids {
                                if delegates
                                    .iter()
                                    .any(|delegate| delegate.id.as_str() == id.as_str())
                                {
                                    continue;
                                }
                                if let Some(entry) = directory.borrow().lookup(&id) {
                                    delegates.push(DelegateItem {
                                        id: entry.id.as_str().into(),
                                        name: entry.name.into(),
                                        kind: entry.kind.display_name().into(),
                                    });
                                }
                            }
                        }
                    });
                if let Ok(window) = selected {
                    active_picker.replace(Some(window));
                }
            }
        });

        wizard.on_remove_delegate({
            let delegates = delegates_model.clone();
            move |idx| {
                if idx >= 0 && (idx as usize) < delegates.row_count() {
                    delegates.remove(idx as usize);
                }
            }
        });

        let on_success = Rc::new(on_success);
        wizard.on_finish({
            let w = w_handle.clone();
            let picker = picker.clone();
            let on_success = on_success.clone();
            move || {
                if let Some(w) = w.upgrade() {
                    close_delegate_picker(&picker);
                    let _ = w.hide();
                    on_success();
                }
            }
        });

        wizard.on_cancel({
            let w = w_handle.clone();
            let picker = picker.clone();
            move || {
                close_delegate_picker(&picker);
                if let Some(w) = w.upgrade() {
                    let _ = w.hide();
                }
            }
        });

        wizard.window().on_close_requested(move || {
            close_delegate_picker(&picker);
            slint::CloseRequestResponse::HideWindow
        });

        let _ = wizard.show();
        Ok(wizard)
    }
}

fn close_delegate_picker(picker: &RefCell<Option<ObjectPickerDialog>>) {
    let dialog = picker.borrow_mut().take();
    if let Some(dialog) = dialog {
        let _ = dialog.hide();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::directory::DemoDirectory;
    use crate::ui::window_manager::{WindowKey, WindowManager};
    use slint::platform::{
        Platform, WindowAdapter,
        software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
    };

    struct Headless;
    impl Platform for Headless {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
            Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
        }
    }

    #[test]
    fn delegation_session_close_hides_child_picker() {
        struct TrackWindows(Rc<RefCell<Vec<Rc<dyn WindowAdapter>>>>);

        impl Platform for TrackWindows {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                let adapter: Rc<dyn WindowAdapter> =
                    MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
                self.0.borrow_mut().push(adapter.clone());
                Ok(adapter)
            }
        }

        let windows = Rc::new(RefCell::new(Vec::new()));
        slint::platform::set_platform(Box::new(TrackWindows(windows.clone()))).unwrap();
        let wizard = DelegationWizardController::show(
            "people".into(),
            "Сотрудники",
            Rc::new(RefCell::new(DemoDirectory::new())),
            || {},
        )
        .unwrap();
        wizard.invoke_add_delegate();
        let picker = windows.borrow().last().unwrap().clone();
        assert_eq!(windows.borrow().len(), 2);
        assert!(picker.window().is_visible());

        let mut manager = WindowManager::new();
        manager.register_with_hide(WindowKey::Delegation("people".into()), wizard, |wizard| {
            wizard.invoke_cancel();
        });
        manager.close_all();
        assert!(!picker.window().is_visible());
    }

    #[test]
    fn operations_create_final_failure_keeps_open_wizard_and_fields() {
        slint::platform::set_platform(Box::new(Headless)).unwrap();
        let mut demo = DemoDirectory::new();
        let parent = ObjectId::from("people");
        DirectoryEditor::create_entry(
            &mut demo,
            &parent,
            ObjectKind::User,
            "Existing user",
            AdAttributes {
                sam_account_name: "occupied-wizard-name".into(),
                ..Default::default()
            },
        )
        .unwrap();
        let directory = Rc::new(RefCell::new(demo));
        let wizard = NewUserWizardController::show(parent, "People", directory, |_| {
            panic!("duplicate must not signal success")
        })
        .unwrap();
        wizard.set_logon_name("occupied-wizard-name".into());
        wizard.set_full_name("Draft user".into());
        wizard.invoke_next_step();
        wizard.set_password("test-only".into());
        wizard.set_confirm_password("test-only".into());
        wizard.invoke_next_step();
        assert_eq!(wizard.get_current_step(), 3);
        wizard.invoke_finish();
        assert!(wizard.window().is_visible());
        assert_eq!(wizard.get_full_name().as_str(), "Draft user");
        assert_eq!(wizard.get_logon_name().as_str(), "occupied-wizard-name");
        assert!(!wizard.get_error_message().is_empty());
    }
}
