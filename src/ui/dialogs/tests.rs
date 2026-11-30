use slint::Model;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use std::{cell::RefCell, rc::Rc};

use super::*;
use crate::directory::{DemoDirectory, DirectoryEditor, DirectoryReader, ObjectId, ObjectKind};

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
    let entry = dir
        .borrow()
        .lookup(&id)
        .expect("Created user not found in directory");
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
    dialog.set_group_type(0); // Security
    dialog.invoke_ok();

    let id = created_id
        .borrow()
        .clone()
        .expect("Group should be created");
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

    let id = created_id
        .borrow()
        .clone()
        .expect("Computer should be created");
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
    let dialog =
        ResetPasswordDialogController::show(ObjectId::from("ivan"), dir.clone(), move || {
            *done_clone.borrow_mut() = true;
        })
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
    let dialog = MoveDialogController::show(ObjectId::from("ivan"), dir.clone(), move || {
        *moved_clone.borrow_mut() = true;
    })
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
    let dialog = RenameDialogController::show(ObjectId::from("ivan"), dir.clone(), move || {
        *renamed_clone.borrow_mut() = true;
    })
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
    let dialog =
        DeleteConfirmDialogController::show(ObjectId::from("people"), dir.clone(), move || {
            *deleted_clone.borrow_mut() = true;
        })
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

    let find = FindWindowController::show(dir.clone(), |_id| {}, |_id| {}, |_id| {})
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

#[test]
fn test_group_membership_add_remove_round_trip_updates_count() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    // Use a group/user pair where the user is NOT already a member at seed time.
    let group = ObjectId::from("hr");
    let user = ObjectId::from("denis");

    let member_in = |d: &DemoDirectory| {
        d.lookup(&group)
            .expect("hr group")
            .attributes
            .members
            .contains(&user)
    };
    let before = member_in(&dir.borrow());
    dir.borrow_mut()
        .add_member(&group, &user)
        .expect("add_member must succeed on demo provider");
    assert!(
        member_in(&dir.borrow()),
        "member must be present in group.members after add_member"
    );

    dir.borrow_mut()
        .remove_member(&group, &user)
        .expect("remove_member must succeed on demo provider");
    assert_eq!(
        member_in(&dir.borrow()),
        before,
        "membership must return to baseline after remove_member"
    );
}

#[test]
fn test_set_enabled_flips_disabled_flag_on_demo_provider() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let ivan = ObjectId::from("ivan");

    let entry = dir.borrow().lookup(&ivan).expect("ivan user");
    let initially_disabled = entry.attributes.is_disabled;
    // set_enabled(true) => is_disabled=false ; set_enabled(false) => is_disabled=true
    dir.borrow_mut()
        .set_enabled(&ivan, !initially_disabled)
        .expect("set_enabled must succeed on demo provider");
    let toggled = dir
        .borrow()
        .lookup(&ivan)
        .expect("ivan user")
        .attributes
        .is_disabled;
    assert_eq!(
        toggled, initially_disabled,
        "is_disabled mirrors the requested enabled argument"
    );
    // Flip to disabled and confirm the flag follows.
    dir.borrow_mut()
        .set_enabled(&ivan, false)
        .expect("set_enabled must succeed on demo provider");
    let disabled_now = dir
        .borrow()
        .lookup(&ivan)
        .expect("ivan user")
        .attributes
        .is_disabled;
    assert!(
        disabled_now,
        "is_disabled must be true after set_enabled(false)"
    );
    dir.borrow_mut()
        .set_enabled(&ivan, true)
        .expect("set_enabled must succeed on demo provider");
    let restored = dir
        .borrow()
        .lookup(&ivan)
        .expect("ivan user")
        .attributes
        .is_disabled;
    assert!(
        !restored,
        "is_disabled must be false after set_enabled(true)"
    );
}

#[test]
fn test_rename_updates_name_through_directory_write() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let id = ObjectId::from("ivan");
    let new_name = "Иван Михайлович Орлов";

    dir.borrow_mut()
        .rename(&id, new_name)
        .expect("rename must succeed on the demo provider");
    let entry_name = dir
        .borrow()
        .lookup(&id)
        .map(|e| e.name.clone())
        .unwrap_or_default();
    assert_eq!(entry_name, new_name);
}

#[test]
fn test_move_changes_parent_through_directory_write() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let id = ObjectId::from("ivan");
    let new_parent = ObjectId::from("hr");

    dir.borrow_mut()
        .move_entry(&id, &new_parent)
        .expect("move_entry must succeed on the demo provider");
    let entry_parent = dir
        .borrow()
        .lookup(&id)
        .map(|e| e.parent.clone())
        .unwrap_or(None);
    assert_eq!(entry_parent, Some(new_parent));
}

#[test]
fn test_delete_confirm_dialog_shows_target_name() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let deleted = Rc::new(RefCell::new(false));

    let deleted_clone = deleted.clone();
    let dialog =
        DeleteConfirmDialogController::show(ObjectId::from("ivan"), dir.clone(), move || {
            *deleted_clone.borrow_mut() = true;
        })
        .expect("Failed to create delete confirm dialog");

    let message = dialog.get_warning_message();
    assert!(
        !message.is_empty(),
        "dangerous confirm dialog must show a message naming the target"
    );
    assert!(
        message.contains("Иван Орлов"),
        "confirm message must contain the object name, got: {message}"
    );
}
