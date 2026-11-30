use vetka::directory::{
    AdAttributes, DemoDirectory, DirectoryEditor, DirectoryReader, ObjectId, ObjectKind,
};

#[test]
fn test_create_and_lookup_user() {
    let mut dir = DemoDirectory::new();
    let parent = ObjectId::from("people");

    let mut attrs = AdAttributes::default();
    attrs.first_name = "Пётр".into();
    attrs.last_name = "Петров".into();
    attrs.display_name = "Пётр Петров".into();
    attrs.sam_account_name = "ppetrov".into();
    attrs.user_principal_name = "ppetrov@vetka.example".into();
    attrs.department = "Отдел разработки".into();
    attrs.title = "Ведущий инженер".into();
    attrs.mail = "ppetrov@vetka.example".into();

    let new_id = dir
        .create_entry(&parent, ObjectKind::User, "Пётр Петров", attrs)
        .expect("Failed to create user");

    let entry = dir.lookup(&new_id).expect("User not found after creation");
    assert_eq!(entry.name, "Пётр Петров");
    assert_eq!(entry.kind, ObjectKind::User);
    assert_eq!(entry.attributes.sam_account_name, "ppetrov");
    assert_eq!(entry.attributes.department, "Отдел разработки");
}

#[test]
fn test_password_reset_and_unlock() {
    let mut dir = DemoDirectory::new();
    let user_id = ObjectId::from("anna");

    // Initially lock or verify
    let entry_before = dir.lookup(&user_id).unwrap();
    assert_eq!(entry_before.attributes.sam_account_name, "asokolova");

    // Reset password and set unlock flag
    let res = dir.reset_password(&user_id, "NewSecurePassword123!", true, true);
    assert!(res.is_ok());

    let entry_after = dir.lookup(&user_id).unwrap();
    assert!(entry_after.attributes.must_change_pwd);
    assert!(!entry_after.attributes.is_locked);
}

#[test]
fn test_accidental_deletion_protection() {
    let mut dir = DemoDirectory::new();
    let it_unit = ObjectId::from("it");

    // Try deleting protected unit without force/override
    let result = dir.delete_entry(&it_unit, false);
    assert!(result.is_err(), "Protected OU must not be deleted");
    assert!(
        result
            .unwrap_err()
            .contains("защищён от случайного удаления")
    );

    // Turn off protection
    let mut entry = dir.lookup(&it_unit).unwrap();
    entry.attributes.protect_from_accidental_deletion = false;
    dir.update_attributes(&it_unit, entry.attributes).unwrap();

    // Now delete should succeed (if empty or recursive)
    let del_res = dir.delete_entry(&it_unit, true);
    assert!(del_res.is_ok());
    assert!(dir.lookup(&it_unit).is_none());
}

#[test]
fn test_group_membership_operations() {
    let mut dir = DemoDirectory::new();
    let group_id = ObjectId::from("admins");
    let user_id = ObjectId::from("denis");

    // Add denis to admins
    dir.add_member(&group_id, &user_id)
        .expect("Failed to add member");

    let group_entry = dir.lookup(&group_id).unwrap();
    assert!(group_entry.attributes.members.contains(&user_id));

    let user_entry = dir.lookup(&user_id).unwrap();
    assert!(user_entry.attributes.member_of.contains(&group_id));

    // Remove member
    dir.remove_member(&group_id, &user_id)
        .expect("Failed to remove member");

    let group_after = dir.lookup(&group_id).unwrap();
    assert!(!group_after.attributes.members.contains(&user_id));
}

#[test]
fn test_ldap_filter_query_evaluation() {
    let dir = DemoDirectory::new();
    let root = ObjectId::from("root");

    // Search users in IT department
    let results = dir.evaluate_query(&root, true, "(&(objectClass=user)(department=ИТ-служба*))");
    assert!(!results.is_empty(), "Expected to find IT users");
    for item in &results {
        assert_eq!(item.kind, ObjectKind::User);
        assert!(item.attributes.department.starts_with("ИТ-служба"));
    }
}

#[test]
fn test_fsmo_role_transfer() {
    let mut dir = DemoDirectory::new();
    let info_before = dir.domain_info();
    assert_eq!(info_before.fsmo.pdc_emulator, "DC1.vetka.example");

    // Transfer PDC role to DC2
    dir.transfer_fsmo_role("pdc_emulator", "DC2.vetka.example")
        .expect("Transfer failed");

    let info_after = dir.domain_info();
    assert_eq!(info_after.fsmo.pdc_emulator, "DC2.vetka.example");
}

#[test]
fn domain_legacy_facade_round_trip() {
    let mut demo = DemoDirectory::new();
    let parent = ObjectId::from("people");
    let attributes = AdAttributes {
        sam_account_name: "facade_test".into(),
        ..Default::default()
    };
    let id = demo
        .create_entry(
            &parent,
            ObjectKind::User,
            "Facade compatibility test",
            attributes,
        )
        .expect("Failed to create user through the directory facade");

    let found = demo
        .lookup(&id)
        .expect("Failed to find the created user through the directory facade");
    assert_eq!(found.id, id);
    assert!(
        demo.search("facade_test")
            .iter()
            .any(|entry| entry.id == id)
    );
}
