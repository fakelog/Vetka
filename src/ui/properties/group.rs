use super::{DraftCopy, GroupMemberItem, GroupPropertiesWindow, build_attributes_model};
use crate::app::properties::Membership;
use crate::directory::ObjectKind;
use crate::directory::{DirectoryEditor, DirectoryReader, Entry, GroupScope, GroupType, ObjectId};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

pub fn show_group_properties<D: DirectoryReader + DirectoryEditor + 'static>(
    entry: &Entry,
    directory: Rc<RefCell<D>>,
    on_save: impl Fn() + 'static,
) -> GroupPropertiesWindow {
    let window = GroupPropertiesWindow::new().expect("Failed to create GroupPropertiesWindow");
    let draft = Rc::new(RefCell::new(DraftCopy::new(entry)));
    let on_save = Rc::new(on_save);

    let attrs = &draft.borrow().attributes;

    window.set_group_name(entry.name.clone().into());
    window.set_sam_account_name(
        if !attrs.sam_account_name.is_empty() {
            attrs.sam_account_name.clone()
        } else {
            entry.name.clone()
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
    window.set_mail(attrs.mail.clone().into());

    let scope_idx = match attrs.group_scope {
        GroupScope::DomainLocal => 0,
        GroupScope::Global => 1,
        GroupScope::Universal => 2,
    };
    window.set_group_scope(scope_idx);

    let type_idx = match attrs.group_type {
        GroupType::Security => 0,
        GroupType::Distribution => 1,
    };
    window.set_group_type(type_idx);

    // Members
    let mut members = Vec::new();
    for mem_id in &attrs.members {
        let name = if let Some(mem_entry) = directory.borrow().lookup(mem_id) {
            if !mem_entry.attributes.display_name.is_empty() {
                mem_entry.attributes.display_name.clone()
            } else {
                mem_entry.name.clone()
            }
        } else {
            mem_id.as_str().to_string()
        };
        members.push(GroupMemberItem {
            name: name.into(),
            folder: "vetka.example/Users".into(),
            is_primary: false,
        });
    }
    window.set_members_list(ModelRc::from(Rc::new(VecModel::from(members))));

    // Member Of
    let mut parent_groups = Vec::new();
    for p_id in &attrs.member_of {
        let name = if let Some(p_entry) = directory.borrow().lookup(p_id) {
            p_entry.name.clone()
        } else {
            p_id.as_str().to_string()
        };
        parent_groups.push(GroupMemberItem {
            name: name.into(),
            folder: "vetka.example/Users".into(),
            is_primary: false,
        });
    }
    window.set_member_of_list(ModelRc::from(Rc::new(VecModel::from(parent_groups))));

    // Managed By
    if let Some(ref mgr_id) = attrs.managed_by {
        if let Some(mgr_entry) = directory.borrow().lookup(mgr_id) {
            window.set_manager_name(mgr_entry.name.clone().into());
            window.set_manager_office(mgr_entry.attributes.office.clone().into());
            window.set_manager_phone(mgr_entry.attributes.telephone_number.clone().into());
            window.set_manager_mail(mgr_entry.attributes.mail.clone().into());
        }
    }
    window.set_manager_can_update_membership(attrs.manager_can_update_membership_list);

    // Object
    window.set_canonical_name(
        if !attrs.canonical_name.is_empty() {
            attrs.canonical_name.clone()
        } else {
            format!("vetka.example/Users/{}", entry.name)
        }
        .into(),
    );
    window.set_object_class("group".into());
    window.set_created_date(
        if !attrs.created.is_empty() {
            attrs.created.clone()
        } else {
            "2026-01-15 10:00:00".into()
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
    let attr_rows = build_attributes_model(attrs, ObjectKind::Group);
    window.set_attributes_list(ModelRc::from(Rc::new(VecModel::from(attr_rows))));

    window.set_is_dirty(false);

    // Sync UI to draft
    let sync_ui_to_draft = {
        let draft = draft.clone();
        let w = window.as_weak();
        move || {
            if let Some(win) = w.upgrade() {
                let mut d = draft.borrow_mut();
                d.attributes.display_name = win.get_group_name().to_string();
                d.attributes.sam_account_name = win.get_sam_account_name().to_string();
                d.attributes.description = win.get_description().to_string();
                d.attributes.mail = win.get_mail().to_string();
                d.attributes.group_scope = match win.get_group_scope() {
                    0 => GroupScope::DomainLocal,
                    1 => GroupScope::Global,
                    _ => GroupScope::Universal,
                };
                d.attributes.group_type = match win.get_group_type() {
                    0 => GroupType::Security,
                    _ => GroupType::Distribution,
                };
                d.attributes.manager_can_update_membership_list =
                    win.get_manager_can_update_membership();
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

    // Callback: add_member_clicked
    {
        let draft = draft.clone();
        let w = window.as_weak();
        window.on_add_member_clicked(move || {
            draft
                .borrow_mut()
                .add_membership(Membership::Members, ObjectId::new("ivanov"));
            if let Some(win) = w.upgrade() {
                win.set_is_dirty(true);
                let mut list: Vec<GroupMemberItem> = win.get_members_list().iter().collect();
                list.push(GroupMemberItem {
                    name: "Иван Иванов".into(),
                    folder: "vetka.example/Users".into(),
                    is_primary: false,
                });
                win.set_members_list(ModelRc::from(Rc::new(VecModel::from(list))));
            }
        });
    }

    // Callback: remove_member_clicked
    {
        let draft = draft.clone();
        let w = window.as_weak();
        window.on_remove_member_clicked(move |idx| {
            let idx = idx as usize;
            if let Some(win) = w.upgrade() {
                let mut list: Vec<GroupMemberItem> = win.get_members_list().iter().collect();
                if idx < list.len() {
                    list.remove(idx);
                    draft
                        .borrow_mut()
                        .remove_membership(Membership::Members, idx);
                    win.set_is_dirty(true);
                    win.set_members_list(ModelRc::from(Rc::new(VecModel::from(list))));
                }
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
                let rows = build_attributes_model(&draft.borrow().attributes, ObjectKind::Group);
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
            let rows = build_attributes_model(&draft.borrow().attributes, ObjectKind::Group);
            if let Some(row) = rows.get(idx) {
                draft.borrow_mut().set_attribute(&row.name, "");
                if let Some(win) = w.upgrade() {
                    win.set_is_dirty(true);
                    let updated =
                        build_attributes_model(&draft.borrow().attributes, ObjectKind::Group);
                    win.set_attributes_list(ModelRc::from(Rc::new(VecModel::from(updated))));
                }
            }
        });
    }

    // Callback: clear_manager_clicked
    {
        let draft = draft.clone();
        let w = window.as_weak();
        window.on_clear_manager_clicked(move || {
            draft.borrow_mut().clear_managed_by();
            if let Some(win) = w.upgrade() {
                win.set_manager_name("".into());
                win.set_manager_office("".into());
                win.set_manager_phone("".into());
                win.set_manager_mail("".into());
                win.set_is_dirty(true);
            }
        });
    }

    window
}
