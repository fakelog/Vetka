use super::{
    BitlockerKeyItem, ComputerPropertiesWindow, DraftCopy, GroupMemberItem, build_attributes_model,
};
use crate::directory::ObjectKind;
use crate::directory::{DirectoryEditor, DirectoryReader, Entry};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

pub fn show_computer_properties<D: DirectoryReader + DirectoryEditor + 'static>(
    entry: &Entry,
    directory: Rc<RefCell<D>>,
    on_save: impl Fn() + 'static,
) -> ComputerPropertiesWindow {
    let window =
        ComputerPropertiesWindow::new().expect("Failed to create ComputerPropertiesWindow");
    let draft = Rc::new(RefCell::new(DraftCopy::new(entry)));
    let on_save = Rc::new(on_save);

    let attrs = &draft.borrow().attributes;

    window.set_computer_name(entry.name.clone().into());
    window.set_sam_account_name(
        if !attrs.sam_account_name.is_empty() {
            attrs.sam_account_name.clone()
        } else {
            format!("{}$", entry.name)
        }
        .into(),
    );
    window.set_dns_host_name(
        if !attrs.dns_host_name.is_empty() {
            attrs.dns_host_name.clone()
        } else {
            format!("{}.vetka.example", entry.name.to_lowercase())
        }
        .into(),
    );
    window.set_description(
        if !attrs.description.is_empty() {
            attrs.description.clone()
        } else {
            entry.description.clone()
        }
        .into(),
    );

    if !attrs.operating_system.is_empty() {
        window.set_operating_system(attrs.operating_system.clone().into());
    }
    if !attrs.os_version.is_empty() {
        window.set_os_version(attrs.os_version.clone().into());
    }
    window.set_service_pack(attrs.service_pack.clone().into());
    window.set_location(attrs.location.clone().into());

    // Member Of
    let mut groups = Vec::new();
    for grp_id in &attrs.member_of {
        let name = if let Some(grp) = directory.borrow().lookup(grp_id) {
            grp.name.clone()
        } else {
            grp_id.as_str().to_string()
        };
        groups.push(GroupMemberItem {
            name: name.into(),
            folder: "vetka.example/Computers".into(),
            is_primary: false,
        });
    }
    if groups.is_empty() {
        groups.push(GroupMemberItem {
            name: "Компьютеры домена".into(),
            folder: "vetka.example/Computers".into(),
            is_primary: true,
        });
    }
    window.set_member_of_list(ModelRc::from(Rc::new(VecModel::from(groups))));

    // Managed By
    if let Some(ref mgr_id) = attrs.managed_by {
        if let Some(mgr_entry) = directory.borrow().lookup(mgr_id) {
            window.set_manager_name(mgr_entry.name.clone().into());
        }
    }

    // LAPS
    if let Some(ref pwd) = attrs.laps_password {
        window.set_laps_password(pwd.clone().into());
    }
    if let Some(ref exp) = attrs.laps_expiration {
        window.set_laps_expiration(exp.clone().into());
    }

    // BitLocker
    let mut bkeys = Vec::new();
    for k in &attrs.bitlocker_recovery_keys {
        bkeys.push(BitlockerKeyItem {
            key_id: k.key_id.clone().into(),
            recovery_password: k.recovery_password.clone().into(),
            created_date: k.created_time.clone().into(),
        });
    }
    // Drive the BitLocker tab through the M7 renderer (B owns
    // `ui/properties/bitlocker.rs`) so the symbol stays reachable on the
    // live UI path without `#[allow]` (M3 5ae6bb4 pattern: wiring over allow).
    super::bitlocker::render_bitlocker_tab(&window, bkeys, -1, false);

    // Object
    window.set_canonical_name(
        if !attrs.canonical_name.is_empty() {
            attrs.canonical_name.clone()
        } else {
            format!("vetka.example/Computers/{}", entry.name)
        }
        .into(),
    );
    window.set_object_class("computer".into());
    window.set_created_date(
        if !attrs.created.is_empty() {
            attrs.created.clone()
        } else {
            "2026-02-10 11:00:00".into()
        }
        .into(),
    );
    window.set_modified_date(
        if !attrs.modified.is_empty() {
            attrs.modified.clone()
        } else {
            "2026-11-20 09:30:00".into()
        }
        .into(),
    );
    window.set_usn_created(attrs.usn.to_string().into());
    window.set_protect_from_deletion(attrs.protect_from_accidental_deletion);

    // Attribute Editor
    let attr_rows = build_attributes_model(attrs, ObjectKind::Computer);
    window.set_attributes_list(ModelRc::from(Rc::new(VecModel::from(attr_rows))));

    window.set_is_dirty(false);

    // Sync UI to draft
    let sync_ui_to_draft = {
        let draft = draft.clone();
        let w = window.as_weak();
        move || {
            if let Some(win) = w.upgrade() {
                let mut d = draft.borrow_mut();
                d.attributes.display_name = win.get_computer_name().to_string();
                d.attributes.sam_account_name = win.get_sam_account_name().to_string();
                d.attributes.dns_host_name = win.get_dns_host_name().to_string();
                d.attributes.description = win.get_description().to_string();
                d.attributes.operating_system = win.get_operating_system().to_string();
                d.attributes.os_version = win.get_os_version().to_string();
                d.attributes.service_pack = win.get_service_pack().to_string();
                d.attributes.location = win.get_location().to_string();
                d.attributes.protect_from_accidental_deletion = win.get_protect_from_deletion();
            }
        }
    };

    // Callback: field_changed
    {
        let draft = draft.clone();
        let w = window.as_weak();
        window.on_field_changed(move || {
            draft.borrow_mut().is_dirty = true;
            if let Some(win) = w.upgrade() {
                win.set_is_dirty(true);
            }
        });
    }

    let submit = Rc::new({
        let draft = draft.clone();
        let directory = directory.clone();
        let sync = sync_ui_to_draft.clone();
        let on_save = on_save.clone();
        let w = window.as_weak();
        move |close: bool| {
            let Some(win) = w.upgrade() else {
                return;
            };
            if win.get_is_saving() {
                return;
            }
            sync();
            win.set_is_saving(true);
            let result = super::save_draft(&mut draft.borrow_mut(), &mut *directory.borrow_mut());
            win.set_is_saving(false);
            match result {
                Ok(()) => {
                    win.set_save_error("".into());
                    win.set_is_dirty(false);
                    on_save();
                    if close {
                        let _ = win.hide();
                    }
                }
                Err(error) => {
                    win.set_save_error(super::save_error_text(error).into());
                    win.set_is_dirty(true);
                }
            }
        }
    });
    window.on_apply_clicked({
        let submit = submit.clone();
        move || submit(false)
    });
    window.on_ok_clicked(move || submit(true));

    // Callback: cancel_clicked
    {
        let w = window.as_weak();
        window.on_cancel_clicked(move || {
            if let Some(win) = w.upgrade() {
                let _ = win.hide();
            }
        });
    }

    // Callback: save_attribute_requested
    {
        let draft = draft.clone();
        let w = window.as_weak();
        window.on_save_attribute_requested(move |name, val| {
            draft.borrow_mut().set_attribute(&name, &val);
            if let Some(win) = w.upgrade() {
                win.set_is_dirty(true);
                let rows = build_attributes_model(&draft.borrow().attributes, ObjectKind::Computer);
                win.set_attributes_list(ModelRc::from(Rc::new(VecModel::from(rows))));
            }
        });
    }

    // Callback: clear_attribute_requested
    {
        let draft = draft.clone();
        let w = window.as_weak();
        window.on_clear_attribute_requested(move |idx| {
            let idx = idx as usize;
            let rows = build_attributes_model(&draft.borrow().attributes, ObjectKind::Computer);
            if let Some(row) = rows.get(idx) {
                draft.borrow_mut().set_attribute(&row.name, "");
                if let Some(win) = w.upgrade() {
                    win.set_is_dirty(true);
                    let updated =
                        build_attributes_model(&draft.borrow().attributes, ObjectKind::Computer);
                    win.set_attributes_list(ModelRc::from(Rc::new(VecModel::from(updated))));
                }
            }
        });
    }

    window
}
