use std::{cell::RefCell, rc::Rc};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::Model;
use vetka::directory::{
    DemoDirectory, DirectoryEditor, DirectoryReader, ObjectId,
};
use vetka::ui::dialogs::{
    DeleteConfirmDialogController, FindWindowController, FsmoDialogController,
    NewOuDialogController, NewUserWizardController, ObjectPickerDialogController,
    RaiseDflDialogController, ResetPasswordDialogController,
};
use vetka::ui::properties::{show_ou_properties, show_user_properties};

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
fn test_e2e_user_creation_and_properties_lifecycle() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let created_id = Rc::new(RefCell::new(None));

    // 1. Create a new user through the wizard controller
    let created_id_clone = created_id.clone();
    let wizard = NewUserWizardController::show(
        ObjectId::from("people"),
        "Сотрудники",
        dir.clone(),
        move |id| {
            *created_id_clone.borrow_mut() = Some(id);
        },
    )
    .expect("Failed to create wizard");

    wizard.set_first_name("Сергей".into());
    wizard.set_last_name("Волков".into());
    wizard.invoke_name_changed();
    assert_eq!(wizard.get_full_name(), "Волков Сергей");

    wizard.set_logon_name("svolkov".into());
    wizard.invoke_name_changed();
    assert_eq!(wizard.get_pre_win2000_name(), "svolkov");

    wizard.invoke_next_step(); // Step 2: Password
    wizard.set_password("SecretP@ss123".into());
    wizard.set_confirm_password("SecretP@ss123".into());
    wizard.set_must_change_pwd(true);
    wizard.invoke_next_step(); // Step 3: Summary

    wizard.invoke_finish();

    // Verify user was created in DemoDirectory
    let user_id = created_id.borrow().clone().expect("User should be created");
    let user_entry = dir.borrow().lookup(&user_id).expect("User must exist in directory");
    assert_eq!(user_entry.name, "Волков Сергей");
    assert_eq!(user_entry.attributes.sam_account_name, "svolkov");
    assert!(user_entry.attributes.must_change_pwd);

    // 2. Open User Properties Window controller for this user
    let saved = Rc::new(RefCell::new(false));
    let saved_flag = saved.clone();
    let prop_win = show_user_properties(&user_entry, dir.clone(), move || {
        *saved_flag.borrow_mut() = true;
    });

    // Check initial values populated into the Slint window
    assert_eq!(prop_win.get_first_name(), "Сергей");
    assert_eq!(prop_win.get_last_name(), "Волков");
    assert_eq!(prop_win.get_sam_account_name(), "svolkov");

    // Modify fields in properties
    prop_win.set_job_title("Ведущий разработчик".into());
    prop_win.set_department("Отдел инноваций".into());
    prop_win.set_office("404".into());
    prop_win.set_is_dirty(true);

    // Invoke "Apply"
    prop_win.invoke_apply_clicked();
    assert!(*saved.borrow(), "Save callback must be invoked on Apply");

    // Verify directory has been updated
    let updated_user = dir.borrow().lookup(&user_id).unwrap();
    assert_eq!(updated_user.attributes.title, "Ведущий разработчик");
    assert_eq!(updated_user.attributes.department, "Отдел инноваций");
    assert_eq!(updated_user.attributes.office, "404");
}

#[test]
fn test_e2e_group_and_ou_creation_with_accidental_deletion_protection() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let created_id = Rc::new(RefCell::new(None));

    // 1. Create a new Organizational Unit
    let created_id_clone = created_id.clone();
    let ou_dialog = NewOuDialogController::show(
        ObjectId::from("root"),
        "vetka.example",
        dir.clone(),
        move |id| {
            *created_id_clone.borrow_mut() = Some(id);
        },
    )
    .expect("Failed to create OU dialog");

    ou_dialog.set_ou_name("Филиал Санкт-Петербург".into());
    ou_dialog.set_description("Северо-Западное региональное отделение".into());
    assert!(ou_dialog.get_protect_accidental_deletion()); // Default must be true
    ou_dialog.invoke_ok();

    let ou_id = created_id.borrow().clone().expect("OU must be created");
    let ou_entry = dir.borrow().lookup(&ou_id).expect("OU must exist");
    assert!(ou_entry.attributes.protect_from_accidental_deletion);

    // 2. Attempt accidental deletion
    let deleted = Rc::new(RefCell::new(false));
    let deleted_flag = deleted.clone();
    let delete_dialog = DeleteConfirmDialogController::show(
        ou_id.clone(),
        dir.clone(),
        move || {
            *deleted_flag.borrow_mut() = true;
        },
    )
    .expect("Failed to create delete dialog");

    assert!(delete_dialog.get_is_protected(), "Delete dialog must detect protected status");
    delete_dialog.invoke_confirm();
    assert!(!*deleted.borrow(), "Protected OU must not be deleted");

    // 3. Remove accidental deletion protection via properties window
    let prop_win = show_ou_properties(&ou_entry, dir.clone(), || {});
    assert!(prop_win.get_protect_from_deletion());
    prop_win.set_protect_from_deletion(false);
    prop_win.set_is_dirty(true);
    prop_win.invoke_apply_clicked();

    // Verify protection turned off in directory
    let ou_after = dir.borrow().lookup(&ou_id).unwrap();
    assert!(!ou_after.attributes.protect_from_accidental_deletion);

    // 4. Now delete should be permitted
    let deleted2 = Rc::new(RefCell::new(false));
    let deleted_flag2 = deleted2.clone();
    let delete_dialog2 = DeleteConfirmDialogController::show(
        ou_id.clone(),
        dir.clone(),
        move || {
            *deleted_flag2.borrow_mut() = true;
        },
    )
    .expect("Failed to create delete dialog");

    assert!(!delete_dialog2.get_is_protected());
    delete_dialog2.invoke_confirm();
    assert!(*deleted2.borrow(), "Unprotected OU deletion should succeed");

    // Verify removed from directory
    assert!(dir.borrow().lookup(&ou_id).is_none());
}

#[test]
fn test_e2e_password_reset_and_unlock() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    let user_id = ObjectId::from("anna");

    // Setup user to be locked
    let mut entry = dir.borrow().lookup(&user_id).unwrap();
    entry.attributes.is_locked = true;
    dir.borrow_mut().update_attributes(&user_id, entry.attributes).unwrap();

    let done = Rc::new(RefCell::new(false));
    let done_flag = done.clone();
    let reset_dialog = ResetPasswordDialogController::show(
        user_id.clone(),
        dir.clone(),
        move || {
            *done_flag.borrow_mut() = true;
        },
    )
    .expect("Failed to create reset password dialog");

    reset_dialog.set_new_password("BrandNewSecurePassword2026!".into());
    reset_dialog.set_confirm_password("BrandNewSecurePassword2026!".into());
    reset_dialog.set_must_change_pwd(true);
    reset_dialog.set_unlock_account(true);
    reset_dialog.invoke_ok();

    assert!(*done.borrow(), "Password reset should complete");

    let user_after = dir.borrow().lookup(&user_id).unwrap();
    assert!(user_after.attributes.must_change_pwd);
    assert!(!user_after.attributes.is_locked);
}

#[test]
fn test_e2e_fsmo_role_transfer_and_dfl_raise() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));
    dir.borrow_mut().set_active_dc("DC2.vetka.example").unwrap();

    let transferred = Rc::new(RefCell::new(false));
    let transferred_flag = transferred.clone();
    let fsmo_dialog = FsmoDialogController::show(dir.clone(), move || {
        *transferred_flag.borrow_mut() = true;
    })
    .expect("Failed to create FSMO dialog");

    assert_eq!(fsmo_dialog.get_pdc_emulator(), "DC1.vetka.example");
    assert_eq!(fsmo_dialog.get_active_dc(), "DC2.vetka.example");

    // Transfer PDC role to DC2
    fsmo_dialog.invoke_transfer_role("pdc_emulator".into());
    assert!(*transferred.borrow());
    assert_eq!(dir.borrow().domain_info().fsmo.pdc_emulator, "DC2.vetka.example");

    // Raise DFL
    let raised = Rc::new(RefCell::new(false));
    let raised_flag = raised.clone();
    let dfl_dialog = RaiseDflDialogController::show(dir.clone(), move || {
        *raised_flag.borrow_mut() = true;
    })
    .expect("Failed to create DFL dialog");

    dfl_dialog.set_selected_level_index(3); // Windows Server 2025
    dfl_dialog.invoke_raise_level();

    assert!(*raised.borrow());
    assert_eq!(dir.borrow().domain_info().dfl, "Windows Server 2025");
}

#[test]
fn test_e2e_find_window_and_object_picker() {
    init_test_platform();
    let dir = Rc::new(RefCell::new(DemoDirectory::new()));

    // Search dialog
    let find_win = FindWindowController::show(
        dir.clone(),
        |_id| {},
        |_id| {},
        |_id| {},
    )
    .expect("Failed to create find window");

    find_win.set_find_type_index(0); // Users, contacts, groups
    find_win.set_name_filter("Орлов".into());
    find_win.invoke_find_now();
    assert!(find_win.get_results().row_count() >= 1);

    // Object Picker with Check Names
    let selected = Rc::new(RefCell::new(Vec::new()));
    let selected_flag = selected.clone();
    let picker = ObjectPickerDialogController::show(dir.clone(), move |ids| {
        *selected_flag.borrow_mut() = ids;
    })
    .expect("Failed to create picker dialog");

    picker.set_input_names("iorlov; asokolova; invalid_user_123".into());
    picker.invoke_check_names();

    let resolved = picker.get_resolved_items();
    assert_eq!(resolved.row_count(), 3);
    assert!(resolved.row_data(0).unwrap().matched);
    assert!(resolved.row_data(1).unwrap().matched);
    assert!(!resolved.row_data(2).unwrap().matched); // invalid_user_123

    picker.invoke_ok();
    assert_eq!(selected.borrow().len(), 2);
}
