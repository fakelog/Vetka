use super::{DraftCopy, ResourcePropertiesWindow, build_attributes_model};
use crate::directory::{DirectoryEditor, DirectoryReader, Entry, ObjectKind};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

pub fn show_resource_properties<D: DirectoryReader + DirectoryEditor + 'static>(
    entry: &Entry,
    directory: Rc<RefCell<D>>,
    on_save: impl Fn() + 'static,
) -> ResourcePropertiesWindow {
    let window =
        ResourcePropertiesWindow::new().expect("Failed to create ResourcePropertiesWindow");
    let draft = Rc::new(RefCell::new(DraftCopy::new(entry)));
    let on_save = Rc::new(on_save);

    let attrs = &draft.borrow().attributes;

    window.set_resource_name(entry.name.clone().into());
    window.set_description(
        if !attrs.description.is_empty() {
            attrs.description.clone()
        } else {
            entry.description.clone()
        }
        .into(),
    );
    window.set_unc_path(attrs.unc_path.clone().into());
    window.set_model_or_location(
        if !attrs.printer_model.is_empty() {
            attrs.printer_model.clone()
        } else {
            attrs.location.clone()
        }
        .into(),
    );
    window.set_resource_kind(
        if entry.kind == ObjectKind::Printer {
            "Принтер"
        } else {
            "Общая папка"
        }
        .into(),
    );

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
            format!("vetka.example/Resources/{}", entry.name)
        }
        .into(),
    );
    window.set_object_class(
        if entry.kind == ObjectKind::Printer {
            "printQueue"
        } else {
            "volume"
        }
        .into(),
    );
    window.set_created_date(
        if !attrs.created.is_empty() {
            attrs.created.clone()
        } else {
            "2026-03-01 14:00:00".into()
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
    let attr_rows = build_attributes_model(attrs, ObjectKind::SharedFolder);
    window.set_attributes_list(ModelRc::from(Rc::new(VecModel::from(attr_rows))));

    window.set_is_dirty(false);

    // Sync UI to draft
    let sync_ui_to_draft = {
        let draft = draft.clone();
        let w = window.as_weak();
        move || {
            if let Some(win) = w.upgrade() {
                let mut d = draft.borrow_mut();
                d.attributes.display_name = win.get_resource_name().to_string();
                d.attributes.description = win.get_description().to_string();
                d.attributes.unc_path = win.get_unc_path().to_string();
                d.attributes.printer_model = win.get_model_or_location().to_string();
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
                let rows =
                    build_attributes_model(&draft.borrow().attributes, ObjectKind::SharedFolder);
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
            let rows = build_attributes_model(&draft.borrow().attributes, ObjectKind::SharedFolder);
            if let Some(row) = rows.get(idx) {
                draft.borrow_mut().set_attribute(&row.name, "");
                if let Some(win) = w.upgrade() {
                    win.set_is_dirty(true);
                    let updated = build_attributes_model(
                        &draft.borrow().attributes,
                        ObjectKind::SharedFolder,
                    );
                    win.set_attributes_list(ModelRc::from(Rc::new(VecModel::from(updated))));
                }
            }
        });
    }

    window
}
