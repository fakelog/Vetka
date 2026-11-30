use super::{DraftCopy, OuPropertiesWindow, build_attributes_model};
use crate::directory::ObjectKind;
use crate::directory::{DirectoryEditor, DirectoryReader, Entry};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

pub fn show_ou_properties<D: DirectoryReader + DirectoryEditor + 'static>(
    entry: &Entry,
    directory: Rc<RefCell<D>>,
    on_save: impl Fn() + 'static,
) -> OuPropertiesWindow {
    let window = OuPropertiesWindow::new().expect("Failed to create OuPropertiesWindow");
    let draft = Rc::new(RefCell::new(DraftCopy::new(entry)));
    let on_save = Rc::new(on_save);

    let attrs = &draft.borrow().attributes;

    window.set_ou_name(entry.name.clone().into());
    window.set_description(
        if !attrs.description.is_empty() {
            attrs.description.clone()
        } else {
            entry.description.clone()
        }
        .into(),
    );
    window.set_street_address(attrs.street_address.clone().into());
    window.set_city(attrs.city.clone().into());
    window.set_state(attrs.state.clone().into());
    window.set_postal_code(attrs.postal_code.clone().into());
    window.set_country(attrs.country.clone().into());

    if let Some(ref mgr_id) = attrs.managed_by {
        if let Some(mgr_entry) = directory.borrow().lookup(mgr_id) {
            window.set_manager_name(mgr_entry.name.clone().into());
        }
    }

    // Object
    window.set_canonical_name(
        if !attrs.canonical_name.is_empty() {
            attrs.canonical_name.clone()
        } else {
            format!("vetka.example/{}", entry.name)
        }
        .into(),
    );
    window.set_object_class("organizationalUnit".into());
    window.set_created_date(
        if !attrs.created.is_empty() {
            attrs.created.clone()
        } else {
            "2026-01-01 00:00:00".into()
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
    let attr_rows = build_attributes_model(attrs, ObjectKind::Unit);
    window.set_attributes_list(ModelRc::from(Rc::new(VecModel::from(attr_rows))));

    window.set_is_dirty(false);

    // Sync UI to draft
    let sync_ui_to_draft = {
        let draft = draft.clone();
        let w = window.as_weak();
        move || {
            if let Some(win) = w.upgrade() {
                let mut d = draft.borrow_mut();
                d.attributes.description = win.get_description().to_string();
                d.attributes.street_address = win.get_street_address().to_string();
                d.attributes.city = win.get_city().to_string();
                d.attributes.state = win.get_state().to_string();
                d.attributes.postal_code = win.get_postal_code().to_string();
                d.attributes.country = win.get_country().to_string();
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
                let rows = build_attributes_model(&draft.borrow().attributes, ObjectKind::Unit);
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
            let rows = build_attributes_model(&draft.borrow().attributes, ObjectKind::Unit);
            if let Some(row) = rows.get(idx) {
                draft.borrow_mut().set_attribute(&row.name, "");
                if let Some(win) = w.upgrade() {
                    win.set_is_dirty(true);
                    let updated =
                        build_attributes_model(&draft.borrow().attributes, ObjectKind::Unit);
                    win.set_attributes_list(ModelRc::from(Rc::new(VecModel::from(updated))));
                }
            }
        });
    }

    window
}
