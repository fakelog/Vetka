slint::slint! {
    #[edition = "1.19"]
    import { UserPropertiesWindow, GroupMemberItem } from "ui/properties/user_properties.slint";
    import { GroupPropertiesWindow } from "ui/properties/group_properties.slint";
    import { ComputerPropertiesWindow, BitlockerKeyItem } from "ui/properties/computer_properties.slint";
    import { OuPropertiesWindow } from "ui/properties/ou_properties.slint";
    import { ResourcePropertiesWindow } from "ui/properties/resource_properties.slint";
    import { MultiUserPropertiesWindow } from "ui/properties/multi_properties.slint";
    import { AttributeEditorTab, AttributeRowData } from "ui/properties/attribute_editor.slint";
    import { SecurityTab, TrusteeItem, AceItem, EffectiveRightItem } from "ui/properties/security_tab.slint";
    import { ObjectTab } from "ui/properties/object_tab.slint";

    export {
        UserPropertiesWindow,
        GroupPropertiesWindow,
        ComputerPropertiesWindow,
        OuPropertiesWindow,
        ResourcePropertiesWindow,
        MultiUserPropertiesWindow,
        GroupMemberItem,
        BitlockerKeyItem,
        AttributeRowData,
        TrusteeItem,
        AceItem,
        EffectiveRightItem
    }
}

pub mod computer;
pub mod group;
pub mod multi;
pub mod ou;
pub mod resource;
pub mod user;

pub use computer::show_computer_properties;
pub use group::show_group_properties;
pub use multi::show_multi_user_properties;
pub use ou::show_ou_properties;
pub use resource::show_resource_properties;
pub use user::show_user_properties;

use crate::app::contracts::{AdAttributes, AttributeValue};

pub use crate::app::properties::{DraftCopy, update_attribute_in_attrs};

fn save_draft(
    draft: &mut DraftCopy,
    directory: &mut impl crate::directory::DirectoryEditor,
) -> Result<(), crate::app::contracts::AppError> {
    draft.submit(|id, attributes| {
        directory
            .update_attributes(id, attributes)
            .map_err(|_| save_error())
    })
}

fn save_error() -> crate::app::contracts::AppError {
    use crate::app::contracts::{AppError, DirectoryErrorCode, DirectoryOperation, Recovery};
    AppError::OperationFailed {
        operation: DirectoryOperation::Update,
        code: DirectoryErrorCode::Unexpected,
        recovery: Recovery::Retry,
    }
}

fn save_error_text(error: crate::app::contracts::AppError) -> &'static str {
    use crate::app::contracts::{AppError, DirectoryErrorCode};
    match error {
        AppError::NotFound { .. }
        | AppError::OperationFailed {
            code: DirectoryErrorCode::NotFound,
            ..
        } => "Объект больше не существует.",
        AppError::OperationFailed {
            code: DirectoryErrorCode::PermissionDenied,
            ..
        } => "Недостаточно прав для сохранения.",
        _ => "Не удалось сохранить изменения. Проверьте состояние объекта и повторите попытку.",
    }
}

pub fn build_attributes_model(attrs: &AdAttributes) -> Vec<AttributeRowData> {
    let mut list = Vec::new();

    let defs: &[(&str, &str, bool)] = &[
        ("displayName", "String", false),
        ("description", "String", false),
        ("mail", "String", false),
        ("telephoneNumber", "String", false),
        ("mobile", "String", false),
        ("physicalDeliveryOfficeName", "String", false),
        ("streetAddress", "String", false),
        ("l", "String", false),
        ("st", "String", false),
        ("postalCode", "String", false),
        ("c", "String", false),
        ("sAMAccountName", "String", true),
        ("userPrincipalName", "String", false),
        ("givenName", "String", false),
        ("sn", "String", false),
        ("initials", "String", false),
        ("title", "String", false),
        ("department", "String", false),
        ("company", "String", false),
        ("profilePath", "String", false),
        ("scriptPath", "String", false),
        ("homeDirectory", "String", false),
        ("homeDrive", "String", false),
        ("userAccountControl", "Integer", false),
        ("dNSHostName", "String", false),
        ("operatingSystem", "String", false),
        ("operatingSystemVersion", "String", false),
        ("whenCreated", "GeneralizedTime", false),
        ("whenChanged", "GeneralizedTime", false),
        ("uSNCreated", "Integer", false),
        ("uSNChanged", "Integer", false),
        ("objectGUID", "String", true),
        ("objectSid", "String", true),
    ];

    for &(name, syntax, is_mandatory) in defs {
        let val_opt = attrs.get_attribute_value(name);
        let val_str = val_opt
            .as_ref()
            .map(|v| v.as_display_string())
            .unwrap_or_default();
        let is_set = val_opt.is_some() && !val_str.is_empty();
        list.push(AttributeRowData {
            name: name.into(),
            syntax: syntax.into(),
            value: val_str.into(),
            is_set,
            is_mandatory,
        });
    }

    for (name, val) in &attrs.custom_attributes {
        list.push(AttributeRowData {
            name: name.clone().into(),
            syntax: val.type_name().into(),
            value: val.as_display_string().into(),
            is_set: true,
            is_mandatory: false,
        });
    }

    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::directory::{
        DemoDirectory, DirectoryEditor, DirectoryReader, Entry, ObjectId, ObjectKind,
    };
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn test_draft_copy_isolation() {
        let dir = DemoDirectory::new();
        let user = dir
            .lookup(&ObjectId::new("ivan"))
            .expect("ivan should exist");
        let mut draft = DraftCopy::new(&user);

        assert_eq!(draft.id, user.id);
        assert_eq!(draft.attributes.display_name, user.attributes.display_name);
        assert!(!draft.is_dirty);

        draft.attributes.display_name = "Modified Name".into();
        draft.is_dirty = true;

        assert_ne!(draft.attributes.display_name, user.attributes.display_name);
        let original = dir.lookup(&ObjectId::new("ivan")).unwrap();
        assert_ne!(original.attributes.display_name, "Modified Name");
    }

    #[test]
    fn test_attribute_editor_model_and_updates() {
        let dir = DemoDirectory::new();
        let user = dir.lookup(&ObjectId::new("ivan")).expect("ivan exists");
        let mut attrs = user.attributes.clone();

        let rows = build_attributes_model(&attrs);
        assert!(
            rows.iter()
                .any(|r| r.name == "sAMAccountName" && r.is_mandatory)
        );
        assert!(rows.iter().any(|r| r.name == "displayName"));

        update_attribute_in_attrs(&mut attrs, "physicalDeliveryOfficeName", "Room 404");
        assert_eq!(attrs.office, "Room 404");

        update_attribute_in_attrs(&mut attrs, "userAccountControl", "66048");
        assert_eq!(attrs.user_account_control, 66048);

        update_attribute_in_attrs(&mut attrs, "employeeNumber", "EMP-9999");
        assert_eq!(
            attrs.custom_attributes.get("employeeNumber"),
            Some(&AttributeValue::String("EMP-9999".into()))
        );

        update_attribute_in_attrs(&mut attrs, "employeeNumber", "");
        assert!(!attrs.custom_attributes.contains_key("employeeNumber"));
    }

    fn headless_platform() {
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{Platform, WindowAdapter};

        struct Headless;

        impl Platform for Headless {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
            }
        }

        slint::platform::set_platform(Box::new(Headless)).unwrap();
    }

    #[test]
    fn properties_failed_save_preserves_draft() {
        headless_platform();
        let directory = Rc::new(RefCell::new(DemoDirectory::new()));
        let id = ObjectId::new("ivan");
        let entry = directory.borrow().lookup(&id).unwrap();
        let updates = Rc::new(std::cell::Cell::new(0));
        let window = show_user_properties(&entry, directory.clone(), {
            let updates = updates.clone();
            move || updates.set(updates.get() + 1)
        });
        window.show().unwrap();
        window.set_description("".into());
        window.set_is_dirty(true);
        window.set_is_saving(true);
        window.invoke_apply_clicked();
        assert_eq!(updates.get(), 0);
        window.set_is_saving(false);
        window.invoke_apply_clicked();
        assert_eq!(updates.get(), 1);
        assert_eq!(directory.borrow().lookup(&id).unwrap().description, "");
        assert!(window.window().is_visible());

        directory.borrow_mut().delete_entry(&id, false).unwrap();
        window.set_description("Правки в открытом окне".into());
        window.set_is_dirty(true);
        window.invoke_ok_clicked();
        assert!(window.window().is_visible());
        assert!(!window.get_save_error().is_empty());
        assert_eq!(window.get_description(), "Правки в открытом окне");
        assert!(window.get_is_dirty());
        assert!(!window.get_is_saving());
        assert_eq!(updates.get(), 1);
        window.invoke_cancel_clicked();
        assert!(!window.window().is_visible());
    }

    #[test]
    fn properties_layout_sections_remain_reachable_at_minimum_sizes() {
        headless_platform();
        let user = UserPropertiesWindow::new().unwrap();
        let computer = ComputerPropertiesWindow::new().unwrap();
        assert_eq!(user.get_section_count(), 10);
        assert_eq!(computer.get_section_count(), 10);
        user.window().set_size(slint::PhysicalSize::new(480, 580));
        computer
            .window()
            .set_size(slint::PhysicalSize::new(470, 550));
        user.show().unwrap();
        computer.show().unwrap();

        for window in [user.window(), computer.window()] {
            use slint::platform::{Key, PointerEventButton, WindowEvent};
            let position = slint::LogicalPosition::new(32.0, 28.0);
            let button = PointerEventButton::Left;
            window.dispatch_event(WindowEvent::WindowActiveChanged(true));
            window.dispatch_event(WindowEvent::PointerMoved { position });
            window.dispatch_event(WindowEvent::PointerPressed { position, button });
            window.dispatch_event(WindowEvent::PointerReleased { position, button });
            for key in std::iter::repeat_n(Key::DownArrow, 9).chain([Key::Return]) {
                window.dispatch_event(WindowEvent::KeyPressed { text: key.into() });
                window.dispatch_event(WindowEvent::KeyReleased { text: key.into() });
            }
        }
        assert_eq!(user.get_current_section(), 9);
        assert_eq!(computer.get_current_section(), 9);
    }

    #[test]
    fn test_all_property_windows_and_controllers() {
        headless_platform();
        let dir = Rc::new(RefCell::new(DemoDirectory::new()));

        // 1. User properties
        let user = dir
            .borrow()
            .lookup(&ObjectId::new("ivan"))
            .expect("ivan exists");
        let saved_called = Rc::new(RefCell::new(0));
        let saved_clone = saved_called.clone();

        let win_user = show_user_properties(&user, dir.clone(), move || {
            *saved_clone.borrow_mut() += 1;
        });

        assert_eq!(win_user.get_sam_account_name(), "iorlov");
        assert!(!win_user.get_is_dirty());

        // Test Apply flow
        win_user.set_display_name("Иван Обновленный".into());
        win_user.set_office("Room 101".into());
        win_user.set_is_dirty(true);
        win_user.invoke_apply_clicked();

        assert_eq!(*saved_called.borrow(), 1);
        assert!(!win_user.get_is_dirty());
        let updated = dir.borrow().lookup(&ObjectId::new("ivan")).unwrap();
        assert_eq!(updated.attributes.display_name, "Иван Обновленный");
        assert_eq!(updated.attributes.office, "Room 101");

        // Test OK flow
        win_user.set_office("Room 102".into());
        win_user.invoke_ok_clicked();
        assert_eq!(*saved_called.borrow(), 2);
        let updated2 = dir.borrow().lookup(&ObjectId::new("ivan")).unwrap();
        assert_eq!(updated2.attributes.office, "Room 102");

        // Test Cancel flow
        let user2 = dir
            .borrow()
            .lookup(&ObjectId::new("anna"))
            .expect("anna exists");
        let initial_office = user2.attributes.office.clone();
        let win_cancel = show_user_properties(&user2, dir.clone(), || {
            panic!("on_save should not be called on cancel");
        });
        win_cancel.set_office("Changed Office But Cancelled".into());
        win_cancel.invoke_cancel_clicked();
        let check = dir.borrow().lookup(&ObjectId::new("anna")).unwrap();
        assert_eq!(check.attributes.office, initial_office);

        // 2. Group properties
        let grp = dir
            .borrow()
            .lookup(&ObjectId::new("admins"))
            .expect("admins exists");
        let win_grp = show_group_properties(&grp, dir.clone(), || {});
        assert_eq!(win_grp.get_sam_account_name(), "Domain Admins");
        assert!(!win_grp.get_is_dirty());

        // 3. Computer properties
        let comp = dir
            .borrow()
            .lookup(&ObjectId::new("dc1"))
            .expect("dc1 exists");
        let win_comp = show_computer_properties(&comp, dir.clone(), || {});
        assert_eq!(win_comp.get_computer_name(), "DC1");
        assert!(!win_comp.get_is_dirty());

        // 4. OU properties
        let ou = dir
            .borrow()
            .lookup(&ObjectId::new("it"))
            .expect("it exists");
        let win_ou = show_ou_properties(&ou, dir.clone(), || {});
        assert_eq!(win_ou.get_ou_name(), "ИТ-служба");
        assert!(!win_ou.get_is_dirty());

        // 5. Resource properties
        let res = Entry {
            id: ObjectId::new("share_docs"),
            parent: Some(ObjectId::new("root")),
            kind: ObjectKind::SharedFolder,
            name: "Документы".into(),
            description: "Общая папка документации".into(),
            attributes: AdAttributes {
                unc_path: "\\\\fileserver\\docs".into(),
                ..Default::default()
            },
            security: Default::default(),
        };
        let win_res = show_resource_properties(&res, dir.clone(), || {});
        assert_eq!(win_res.get_resource_name(), "Документы");
        assert!(!win_res.get_is_dirty());

        // 6. Multi properties
        let u1 = dir.borrow().lookup(&ObjectId::new("ivan")).unwrap();
        let u2 = dir.borrow().lookup(&ObjectId::new("anna")).unwrap();
        let win_multi = show_multi_user_properties(&[u1, u2], dir.clone(), || {});
        assert_eq!(win_multi.get_selected_count(), 2);
        assert!(!win_multi.get_is_dirty());
    }
}
