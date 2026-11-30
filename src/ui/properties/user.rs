use super::{DraftCopy, GroupMemberItem, UserPropertiesWindow, build_attributes_model};
use crate::app::properties::Membership;
use crate::directory::ObjectKind;
use crate::directory::{DirectoryEditor, DirectoryReader, Entry, ObjectId};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

pub fn show_user_properties<D: DirectoryReader + DirectoryEditor + 'static>(
    entry: &Entry,
    directory: Rc<RefCell<D>>,
    on_save: impl Fn() + 'static,
) -> UserPropertiesWindow {
    let window = UserPropertiesWindow::new().expect("Failed to create UserPropertiesWindow");
    let draft = Rc::new(RefCell::new(DraftCopy::new(entry)));
    let on_save = Rc::new(on_save);

    // Initial population from draft
    let attrs = &draft.borrow().attributes;

    window.set_first_name(attrs.first_name.clone().into());
    window.set_last_name(attrs.last_name.clone().into());
    window.set_initials(attrs.initials.clone().into());
    window.set_display_name(
        if !attrs.display_name.is_empty() {
            attrs.display_name.clone()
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
    window.set_office(attrs.office.clone().into());
    window.set_telephone_number(attrs.telephone_number.clone().into());
    window.set_mail(attrs.mail.clone().into());
    window.set_web_page("".into());

    window.set_street_address(attrs.street_address.clone().into());
    window.set_city(attrs.city.clone().into());
    window.set_state(attrs.state.clone().into());
    window.set_postal_code(attrs.postal_code.clone().into());
    window.set_country(attrs.country.clone().into());

    window.set_mobile(attrs.mobile.clone().into());

    window.set_job_title(attrs.title.clone().into());
    window.set_department(attrs.department.clone().into());
    window.set_company(attrs.company.clone().into());

    // Resolve manager name
    if let Some(ref mgr_id) = attrs.manager {
        if let Some(mgr_entry) = directory.borrow().lookup(mgr_id) {
            window.set_manager_name(
                if !mgr_entry.attributes.display_name.is_empty() {
                    mgr_entry.attributes.display_name.clone()
                } else {
                    mgr_entry.name.clone()
                }
                .into(),
            );
        }
    }

    // Direct reports
    let mut reports = Vec::new();
    for rep_id in &attrs.direct_reports {
        if let Some(rep_entry) = directory.borrow().lookup(rep_id) {
            reports.push(
                if !rep_entry.attributes.display_name.is_empty() {
                    rep_entry.attributes.display_name.clone()
                } else {
                    rep_entry.name.clone()
                }
                .into(),
            );
        }
    }
    window.set_direct_reports(ModelRc::from(Rc::new(VecModel::from(reports))));

    // Account tab
    window.set_sam_account_name(attrs.sam_account_name.clone().into());
    let (upn_prefix, upn_suffix) =
        if let Some((prefix, suffix)) = attrs.user_principal_name.split_once('@') {
            (prefix.to_string(), format!("@{}", suffix))
        } else {
            (attrs.sam_account_name.clone(), "@vetka.example".to_string())
        };
    window.set_upn_prefix(upn_prefix.into());
    window.set_upn_suffix(upn_suffix.into());

    window.set_must_change_pwd(attrs.must_change_pwd);
    window.set_cannot_change_pwd(attrs.cannot_change_pwd);
    window.set_pwd_never_expires(attrs.pwd_never_expires);
    window.set_is_disabled(attrs.is_disabled);
    window.set_smartcard_required(attrs.smartcard_required);
    window.set_is_locked(attrs.is_locked);
    window.set_account_expires_never(attrs.account_expires.is_none());
    if let Some(ref exp) = attrs.account_expires {
        window.set_account_expires_date(exp.clone().into());
    }

    // Profile tab
    window.set_profile_path(attrs.profile_path.clone().into());
    window.set_script_path(attrs.script_path.clone().into());
    window.set_home_folder_local_path(attrs.home_directory.clone().into());
    if !attrs.home_drive.is_empty() {
        window.set_home_drive_letter(attrs.home_drive.clone().into());
        window.set_home_folder_local(false);
    } else {
        window.set_home_folder_local(true);
    }

    // Member Of
    let mut member_groups = Vec::new();
    for grp_id in &attrs.member_of {
        let name = if let Some(grp_entry) = directory.borrow().lookup(grp_id) {
            grp_entry.name.clone()
        } else {
            grp_id.as_str().to_string()
        };
        member_groups.push(GroupMemberItem {
            name: name.into(),
            folder: "vetka.example/Users".into(),
            is_primary: grp_id.as_str() == "Domain Users" || grp_id.as_str() == "domain_users",
        });
    }
    if member_groups.is_empty() {
        member_groups.push(GroupMemberItem {
            name: "Пользователи домена".into(),
            folder: "vetka.example/Users".into(),
            is_primary: true,
        });
    }
    window.set_member_of_list(ModelRc::from(Rc::new(VecModel::from(member_groups))));

    // Object tab
    window.set_canonical_name(
        if !attrs.canonical_name.is_empty() {
            attrs.canonical_name.clone()
        } else {
            format!("vetka.example/Users/{}", entry.name)
        }
        .into(),
    );
    window.set_object_class("user".into());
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

    // Attribute Editor model
    let attr_rows = build_attributes_model(attrs, ObjectKind::User);
    window.set_attributes_list(ModelRc::from(Rc::new(VecModel::from(attr_rows))));

    window.set_is_dirty(false);

    // Helpers
    let sync_ui_to_draft = {
        let draft = draft.clone();
        let w = window.as_weak();
        move || {
            if let Some(win) = w.upgrade() {
                let mut d = draft.borrow_mut();
                d.attributes.first_name = win.get_first_name().to_string();
                d.attributes.last_name = win.get_last_name().to_string();
                d.attributes.initials = win.get_initials().to_string();
                d.attributes.display_name = win.get_display_name().to_string();
                d.attributes.description = win.get_description().to_string();
                d.attributes.office = win.get_office().to_string();
                d.attributes.telephone_number = win.get_telephone_number().to_string();
                d.attributes.mail = win.get_mail().to_string();
                d.attributes.street_address = win.get_street_address().to_string();
                d.attributes.city = win.get_city().to_string();
                d.attributes.state = win.get_state().to_string();
                d.attributes.postal_code = win.get_postal_code().to_string();
                d.attributes.country = win.get_country().to_string();
                d.attributes.mobile = win.get_mobile().to_string();
                d.attributes.title = win.get_job_title().to_string();
                d.attributes.department = win.get_department().to_string();
                d.attributes.company = win.get_company().to_string();
                d.attributes.sam_account_name = win.get_sam_account_name().to_string();
                d.attributes.user_principal_name =
                    format!("{}{}", win.get_upn_prefix(), win.get_upn_suffix());
                d.attributes.must_change_pwd = win.get_must_change_pwd();
                d.attributes.cannot_change_pwd = win.get_cannot_change_pwd();
                d.attributes.pwd_never_expires = win.get_pwd_never_expires();
                d.attributes.is_disabled = win.get_is_disabled();
                d.attributes.smartcard_required = win.get_smartcard_required();
                d.attributes.is_locked = win.get_is_locked();
                d.attributes.profile_path = win.get_profile_path().to_string();
                d.attributes.script_path = win.get_script_path().to_string();
                d.attributes.home_directory = win.get_home_folder_local_path().to_string();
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
                let rows = build_attributes_model(&draft.borrow().attributes, ObjectKind::User);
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
            let rows = build_attributes_model(&draft.borrow().attributes, ObjectKind::User);
            if let Some(row) = rows.get(idx) {
                draft.borrow_mut().set_attribute(&row.name, "");
                if let Some(win) = w.upgrade() {
                    win.set_is_dirty(true);
                    let updated =
                        build_attributes_model(&draft.borrow().attributes, ObjectKind::User);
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
            draft.borrow_mut().set_user_manager(None);
            if let Some(win) = w.upgrade() {
                win.set_manager_name("".into());
                win.set_is_dirty(true);
            }
        });
    }

    // Callback: change_manager_clicked
    {
        let draft = draft.clone();
        let w = window.as_weak();
        window.on_change_manager_clicked(move || {
            draft
                .borrow_mut()
                .set_user_manager(Some(ObjectId::new("ivanov")));
            if let Some(win) = w.upgrade() {
                win.set_manager_name("Иван Иванов".into());
                win.set_is_dirty(true);
            }
        });
    }

    // Callback: add_group_clicked
    {
        let draft = draft.clone();
        let w = window.as_weak();
        window.on_add_group_clicked(move || {
            draft
                .borrow_mut()
                .add_membership(Membership::MemberOf, ObjectId::new("domain_admins"));
            if let Some(win) = w.upgrade() {
                win.set_is_dirty(true);
                // Add to UI list
                let mut list: Vec<GroupMemberItem> = win.get_member_of_list().iter().collect();
                list.push(GroupMemberItem {
                    name: "Администраторы домена".into(),
                    folder: "vetka.example/Users".into(),
                    is_primary: false,
                });
                win.set_member_of_list(ModelRc::from(Rc::new(VecModel::from(list))));
            }
        });
    }

    // Callback: remove_group_clicked
    {
        let draft = draft.clone();
        let w = window.as_weak();
        window.on_remove_group_clicked(move |idx| {
            let idx = idx as usize;
            if let Some(win) = w.upgrade() {
                let mut list: Vec<GroupMemberItem> = win.get_member_of_list().iter().collect();
                if idx < list.len() && !list[idx].is_primary {
                    list.remove(idx);
                    draft
                        .borrow_mut()
                        .remove_membership(Membership::MemberOf, idx);
                    win.set_is_dirty(true);
                    win.set_member_of_list(ModelRc::from(Rc::new(VecModel::from(list))));
                }
            }
        });
    }

    // Callback: set_primary_group_clicked
    {
        let draft = draft.clone();
        let w = window.as_weak();
        window.on_set_primary_group_clicked(move |idx| {
            let idx = idx as usize;
            if let Some(win) = w.upgrade() {
                let mut list: Vec<GroupMemberItem> = win.get_member_of_list().iter().collect();
                if idx < list.len() {
                    for (i, item) in list.iter_mut().enumerate() {
                        item.is_primary = i == idx;
                    }
                    let p_name = list[idx].name.clone();
                    win.set_primary_group_name(p_name);
                    win.set_member_of_list(ModelRc::from(Rc::new(VecModel::from(list))));
                    draft.borrow_mut().set_primary_group(513);
                    win.set_is_dirty(true);
                }
            }
        });
    }

    window
}
