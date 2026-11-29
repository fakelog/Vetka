use std::{cell::RefCell, rc::Rc};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::Model;

use crate::directory::{DemoDirectory, DirectoryEditor, DirectoryReader, ObjectId, ObjectKind};
use super::*;

struct Headless;

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
    }
}

fn init_test_platform() {
    let _ = slint::platform::set_platform(Box::new(Headless));
}

#[test]
fn test_new_user_wizard_flow() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let created_id = Rc::new(RefCell::new(None));

    let created_id_clone = created_id.clone();
    let wizard = NewUserWizardController::show(
        ObjectId::from("users_container"),
        "Users",
        dir.clone(),
        move |id| {
            *created_id_clone.borrow_mut() = Some(id);
        },
    )
    .expect("Failed to create wizard");

    // Initial state
    assert_eq!(wizard.get_current_step(), 1);

    // Auto-complete name and SAM
    wizard.set_first_name("Петр".into());
    wizard.set_last_name("Петров".into());
    wizard.invoke_name_changed();
    assert_eq!(wizard.get_full_name(), "Петров Петр");

    wizard.set_logon_name("petrov".into());
    wizard.invoke_name_changed();
    assert_eq!(wizard.get_pre_win2000_name(), "petrov");

    // Advance to step 2
    wizard.invoke_next_step();
    assert_eq!(wizard.get_current_step(), 2);

    // Step 2: Password mismatch check
    wizard.set_password("Secret123!".into());
    wizard.set_confirm_password("Secret456!".into());
    wizard.invoke_next_step();
    assert_eq!(wizard.get_current_step(), 2);
    assert!(!wizard.get_error_message().is_empty());

    // Password match
    wizard.set_confirm_password("Secret123!".into());
    wizard.invoke_next_step();
    assert_eq!(wizard.get_current_step(), 3);
    assert!(wizard.get_error_message().is_empty());

    // Finish
    wizard.invoke_finish();
    let id = created_id.borrow().clone().expect("User should be created");
    let entry = dir.borrow().lookup(&id).expect("Created user not found in directory");
    assert_eq!(entry.name, "Петров Петр");
    assert_eq!(entry.attributes.sam_account_name, "petrov");
    assert_eq!(entry.attributes.user_principal_name, "petrov@vetka.example");
    assert!(entry.attributes.must_change_pwd);
}

#[test]
fn test_new_group_dialog() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let created_id = Rc::new(RefCell::new(None));

    let created_id_clone = created_id.clone();
    let dialog = NewGroupDialogController::show(
        ObjectId::from("groups"),
        "Группы",
        dir.clone(),
        move |id| {
            *created_id_clone.borrow_mut() = Some(id);
        },
    )
    .expect("Failed to create group dialog");

    dialog.set_group_name("DevOps".into());
    dialog.invoke_name_changed();
    assert_eq!(dialog.get_pre_win2000_name(), "DevOps");

    dialog.set_group_scope(2); // Universal
    dialog.set_group_type(0);  // Security
    dialog.invoke_ok();

    let id = created_id.borrow().clone().expect("Group should be created");
    let entry = dir.borrow().lookup(&id).expect("Group not found");
    assert_eq!(entry.name, "DevOps");
    assert_eq!(entry.kind, ObjectKind::Group);
}

#[test]
fn test_new_ou_dialog_accidental_protection() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let created_id = Rc::new(RefCell::new(None));

    let created_id_clone = created_id.clone();
    let dialog = NewOuDialogController::show(
        ObjectId::from("root"),
        "vetka.example",
        dir.clone(),
        move |id| {
            *created_id_clone.borrow_mut() = Some(id);
        },
    )
    .expect("Failed to create OU dialog");

    // Protected by default
    assert!(dialog.get_protect_accidental_deletion());

    dialog.set_ou_name("Отдел тестирования".into());
    dialog.invoke_ok();

    let id = created_id.borrow().clone().expect("OU should be created");
    let entry = dir.borrow().lookup(&id).expect("OU not found");
    assert_eq!(entry.name, "Отдел тестирования");
    assert!(entry.attributes.protect_from_accidental_deletion);
}

#[test]
fn test_new_computer_dialog() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let created_id = Rc::new(RefCell::new(None));

    let created_id_clone = created_id.clone();
    let dialog = NewComputerDialogController::show(
        ObjectId::from("computers_container"),
        "Computers",
        dir.clone(),
        move |id| {
            *created_id_clone.borrow_mut() = Some(id);
        },
    )
    .expect("Failed to create computer dialog");

    dialog.set_computer_name("WS-TEST-99".into());
    dialog.invoke_name_changed();
    assert_eq!(dialog.get_pre_win2000_name(), "WS-TEST-99$");

    dialog.invoke_ok();

    let id = created_id.borrow().clone().expect("Computer should be created");
    let entry = dir.borrow().lookup(&id).expect("Computer not found");
    assert_eq!(entry.name, "WS-TEST-99");
    assert_eq!(entry.attributes.sam_account_name, "WS-TEST-99$");
    assert_eq!(entry.attributes.dns_host_name, "ws-test-99.vetka.example");
}

#[test]
fn test_reset_password_dialog() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let done = Rc::new(RefCell::new(false));

    let done_clone = done.clone();
    let dialog = ResetPasswordDialogController::show(
        ObjectId::from("ivan"),
        dir.clone(),
        move || {
            *done_clone.borrow_mut() = true;
        },
    )
    .expect("Failed to create reset password dialog");

    assert_eq!(dialog.get_user_display_name(), "Иван Орлов");

    dialog.set_new_password("P@ssw0rd2026!".into());
    dialog.set_confirm_password("P@ssw0rd2026!".into());
    dialog.set_must_change_pwd(true);
    dialog.set_unlock_account(true);
    dialog.invoke_ok();

    assert!(*done.borrow());
    let entry = dir.borrow().lookup(&ObjectId::from("ivan")).unwrap();
    assert!(entry.attributes.must_change_pwd);
    assert!(!entry.attributes.is_locked);
}

#[test]
fn test_move_dialog() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let moved = Rc::new(RefCell::new(false));

    let moved_clone = moved.clone();
    let dialog = MoveDialogController::show(
        ObjectId::from("ivan"),
        dir.clone(),
        move || {
            *moved_clone.borrow_mut() = true;
        },
    )
    .expect("Failed to create move dialog");

    assert_eq!(dialog.get_object_name(), "Иван Орлов");
    assert!(dialog.get_containers().row_count() > 0);

    // Select HR OU as target
    dialog.set_selected_target_id("hr".into());
    dialog.invoke_ok();

    assert!(*moved.borrow());
    let entry = dir.borrow().lookup(&ObjectId::from("ivan")).unwrap();
    assert_eq!(entry.parent, Some(ObjectId::from("hr")));
}

#[test]
fn test_rename_dialog() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let renamed = Rc::new(RefCell::new(false));

    let renamed_clone = renamed.clone();
    let dialog = RenameDialogController::show(
        ObjectId::from("ivan"),
        dir.clone(),
        move || {
            *renamed_clone.borrow_mut() = true;
        },
    )
    .expect("Failed to create rename dialog");

    assert_eq!(dialog.get_current_name(), "Иван Орлов");
    dialog.set_new_name("Иван Михайлович Орлов".into());
    dialog.invoke_ok();

    assert!(*renamed.borrow());
    let entry = dir.borrow().lookup(&ObjectId::from("ivan")).unwrap();
    assert_eq!(entry.name, "Иван Михайлович Орлов");
}

#[test]
fn test_delete_confirm_dialog_prevents_protected_ou() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let deleted = Rc::new(RefCell::new(false));

    // "people" OU is protected from accidental deletion in DemoDirectory
    let deleted_clone = deleted.clone();
    let dialog = DeleteConfirmDialogController::show(
        ObjectId::from("people"),
        dir.clone(),
        move || {
            *deleted_clone.borrow_mut() = true;
        },
    )
    .expect("Failed to create delete dialog");

    assert!(dialog.get_is_protected());
    dialog.invoke_confirm();

    // Must NOT be deleted because it is protected
    assert!(!*deleted.borrow());
    assert!(!dialog.get_warning_message().is_empty());
    assert!(dir.borrow().lookup(&ObjectId::from("people")).is_some());
}

#[test]
fn test_fsmo_role_transfer() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    dir.borrow_mut().set_active_dc("DC2.vetka.example").unwrap();
    let transferred = Rc::new(RefCell::new(false));

    let transferred_clone = transferred.clone();
    let dialog = FsmoDialogController::show(dir.clone(), move || {
        *transferred_clone.borrow_mut() = true;
    })
    .expect("Failed to create FSMO dialog");

    assert_eq!(dialog.get_rid_master(), "DC1.vetka.example");
    assert_eq!(dialog.get_active_dc(), "DC2.vetka.example");

    dialog.invoke_transfer_role("rid_master".into());
    assert!(*transferred.borrow());
    assert_eq!(dialog.get_rid_master(), "DC2.vetka.example");

    let info = dir.borrow().domain_info();
    assert_eq!(info.fsmo.rid_master, "DC2.vetka.example");
}

#[test]
fn test_raise_dfl_dialog() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let raised = Rc::new(RefCell::new(false));

    let raised_clone = raised.clone();
    let dialog = RaiseDflDialogController::show(dir.clone(), move || {
        *raised_clone.borrow_mut() = true;
    })
    .expect("Failed to create Raise DFL dialog");

    dialog.set_selected_level_index(3); // Windows Server 2025
    dialog.invoke_raise_level();

    assert!(*raised.borrow());
    let info = dir.borrow().domain_info();
    assert_eq!(info.dfl, "Windows Server 2025");
}

#[test]
fn test_find_window_search() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));

    let find = FindWindowController::show(
        dir.clone(),
        |_id| {},
        |_id| {},
        |_id| {},
    )
    .expect("Failed to create find window");

    // Standard search for "Орлов"
    find.set_find_type_index(0); // Users, contacts, groups
    find.set_name_filter("Орлов".into());
    find.invoke_find_now();

    assert!(find.get_results().row_count() >= 1);
    let first = find.get_results().row_data(0).unwrap();
    assert!(first.name.contains("Орлов"));

    // Clear
    find.invoke_clear_all();
    assert_eq!(find.get_results().row_count(), 0);
}

#[test]
fn test_object_picker_check_names() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let selected = Rc::new(RefCell::new(Vec::new()));

    let selected_clone = selected.clone();
    let picker = ObjectPickerDialogController::show(dir.clone(), move |ids| {
        *selected_clone.borrow_mut() = ids;
    })
    .expect("Failed to create picker dialog");

    picker.set_input_names("iorlov; admins; nonexistent_user".into());
    picker.invoke_check_names();

    assert_eq!(picker.get_resolved_items().row_count(), 3);
    assert!(picker.get_resolved_items().row_data(0).unwrap().matched);
    assert!(picker.get_resolved_items().row_data(1).unwrap().matched);
    assert!(!picker.get_resolved_items().row_data(2).unwrap().matched);

    picker.invoke_ok();
    assert_eq!(selected.borrow().len(), 2);
}
