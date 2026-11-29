use super::MultiUserPropertiesWindow;
use crate::app::{contracts::EntryPatch, properties::bulk_attributes};
use crate::directory::{DirectoryEditor, DirectoryReader, Entry, ObjectId};
use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;

pub fn show_multi_user_properties<D: DirectoryReader + DirectoryEditor + 'static>(
    entries: &[Entry],
    directory: Rc<RefCell<D>>,
    on_save: impl Fn() + 'static,
) -> MultiUserPropertiesWindow {
    let window =
        MultiUserPropertiesWindow::new().expect("Failed to create MultiUserPropertiesWindow");
    let entry_ids: Vec<ObjectId> = entries.iter().map(|e| e.id.clone()).collect();
    let on_save = Rc::new(on_save);

    window.set_selected_count(entries.len() as i32);
    window.set_is_dirty(false);

    let submit = Rc::new({
        let w = window.as_weak();
        move |close: bool| {
            let Some(win) = w.upgrade() else {
                return;
            };
            if win.get_is_saving() {
                return;
            }

            let patch = EntryPatch {
                description: win
                    .get_apply_description()
                    .then(|| win.get_description().to_string()),
                office: win.get_apply_office().then(|| win.get_office().to_string()),
                telephone_number: win
                    .get_apply_telephone()
                    .then(|| win.get_telephone_number().to_string()),
                title: win
                    .get_apply_title()
                    .then(|| win.get_job_title().to_string()),
                department: win
                    .get_apply_department()
                    .then(|| win.get_department().to_string()),
                company: win
                    .get_apply_company()
                    .then(|| win.get_company().to_string()),
                manager: win
                    .get_apply_manager()
                    .then(|| Some(ObjectId::new(win.get_manager_name().to_string()))),
                pwd_never_expires: win
                    .get_apply_pwd_never_expires()
                    .then(|| win.get_pwd_never_expires()),
                is_disabled: win.get_apply_is_disabled().then(|| win.get_is_disabled()),
                street_address: win
                    .get_apply_street()
                    .then(|| win.get_street_address().to_string()),
                city: win.get_apply_city().then(|| win.get_city().to_string()),
                state: win.get_apply_state().then(|| win.get_state().to_string()),
                postal_code: win
                    .get_apply_postal_code()
                    .then(|| win.get_postal_code().to_string()),
                country: win
                    .get_apply_country()
                    .then(|| win.get_country().to_string()),
                ..EntryPatch::default()
            };
            win.set_is_saving(true);
            let (saved, failed) = {
                let mut directory = directory.borrow_mut();
                let mut saved = 0;
                let mut failed = 0;
                for id in &entry_ids {
                    let result = directory.lookup(id).is_some_and(|entry| {
                        directory
                            .update_attributes(id, bulk_attributes(entry.attributes, &patch))
                            .is_ok()
                    });
                    if result {
                        saved += 1;
                    } else {
                        failed += 1;
                    }
                }
                (saved, failed)
            };
            win.set_is_saving(false);
            win.set_is_dirty(failed > 0);
            if failed > 0 {
                win.set_save_error(
                    format!("Обновлено объектов: {saved}. Не удалось сохранить: {failed}.").into(),
                );
            } else {
                win.set_save_error("".into());
            }
            if saved > 0 {
                on_save();
            }
            if close && failed == 0 {
                let _ = win.hide();
            }
        }
    });

    // Callback: field_changed
    {
        let w = window.as_weak();
        window.on_field_changed(move || {
            if let Some(win) = w.upgrade() {
                win.set_is_dirty(true);
            }
        });
    }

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

    window
}
