//! LAPS tab renderer for Vetka M7 (implementer A).
//!
//! Drives the LAPS section of `ComputerPropertiesWindow` (the read/copy/expiry
//! controls already declared in `ui/properties/computer_properties.slint`).
//!
//! Inward layer boundary: this module is `ui/properties/*` and therefore must
//! NOT depend on `domain`. It receives only plain values (account name,
//! password, expiration) and a clipboard-effect closure from the caller, never
//! an `Entry` or `AdAttributes`. The demo/provider resolution of the LAPS
//! descriptor lives in `app::operations::laps` (the `app` layer), which is the
//! only layer `ui` may depend on.

use slint::ComponentHandle;

/// Render the LAPS tab fields of an already-constructed `ComputerPropertiesWindow`.
///
/// `laps_account`, `laps_password` and `laps_expiration` are plain strings the
/// caller resolved through the provider (never a `domain` type). The copy
/// effect is emitted by `on_copy` — the clipboard path is exercised, never a
/// silent no-op.
pub fn render_laps_tab(
    window: &crate::ui::properties::ComputerPropertiesWindow,
    laps_account: &str,
    laps_password: &str,
    laps_expiration: &str,
) {
    window.set_laps_account(laps_account.into());
    window.set_laps_password(laps_password.into());
    window.set_laps_expiration(laps_expiration.into());
    window.set_laps_show_password(false);
}

/// Wire the `copy_laps_clicked` callback of `window` to emit the copy effect.
///
/// The callback reads the current `laps_password` from the window and forwards
/// it to `on_copy`, so the copy path is exercised end-to-end (the demo test
/// asserts the effect was emitted). Returns nothing — the window owns the
/// callback lifetime.
pub fn wire_laps_copy_callback(
    window: &crate::ui::properties::ComputerPropertiesWindow,
    on_copy: impl Fn(String) + 'static,
) {
    let w = window.as_weak();
    window.on_copy_laps_clicked(move || {
        if let Some(win) = w.upgrade() {
            on_copy(win.get_laps_password().to_string());
        }
    });
}

/// Return the LAPS tab index within the computer properties section list.
///
/// The section list in `computer_properties.slint` declares "LAPS" at index 5
/// (0-based: Общие=0, ОС=1, Член групп=2, Размещение=3, Управление=4,
/// LAPS=5, BitLocker=6, Объект=7, Безопасность=8, Редактор атрибутов=9).
pub const LAPS_TAB_INDEX: usize = 5;

#[cfg(test)]
mod tests {
    use super::*;
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use slint::platform::{Platform, WindowAdapter};
    use std::cell::RefCell;
    use std::rc::Rc;

    fn headless_platform() {
        struct Headless;
        impl Platform for Headless {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
            }
        }
        let _ = slint::platform::set_platform(Box::new(Headless));
    }

    #[test]
    fn laps_tab_index_is_the_laps_section() {
        // Mirror the section list declared in computer_properties.slint.
        let sections = [
            "Общие",
            "Операционная система",
            "Член групп",
            "Размещение",
            "Управление",
            "LAPS",
            "BitLocker",
            "Объект",
            "Безопасность",
            "Редактор атрибутов",
        ];
        assert_eq!(sections[LAPS_TAB_INDEX], "LAPS");
    }

    #[test]
    fn laps_renderer_sets_fields_and_default_visibility() {
        headless_platform();
        let window = crate::ui::properties::ComputerPropertiesWindow::new()
            .expect("Failed to create ComputerPropertiesWindow");
        render_laps_tab(
            &window,
            "Administrator",
            "kL9#mP2$vR7@wQ1!",
            "2026-12-01 12:00:00",
        );
        assert_eq!(window.get_laps_account(), "Administrator");
        assert_eq!(window.get_laps_password(), "kL9#mP2$vR7@wQ1!");
        assert_eq!(window.get_laps_expiration(), "2026-12-01 12:00:00");
        assert!(!window.get_laps_show_password());
    }

    #[test]
    fn laps_copy_callback_emits_the_copy_effect() {
        headless_platform();
        let window = crate::ui::properties::ComputerPropertiesWindow::new()
            .expect("Failed to create ComputerPropertiesWindow");
        render_laps_tab(
            &window,
            "Administrator",
            "kL9#mP2$vR7@wQ1!",
            "2026-12-01 12:00:00",
        );
        let copied = Rc::new(RefCell::new(String::new()));
        let copied_clone = copied.clone();
        wire_laps_copy_callback(&window, move |value| *copied_clone.borrow_mut() = value);
        window.invoke_copy_laps_clicked();
        assert_eq!(*copied.borrow(), "kL9#mP2$vR7@wQ1!");
    }

    #[test]
    fn laps_copy_callback_emits_empty_when_no_password() {
        headless_platform();
        let window = crate::ui::properties::ComputerPropertiesWindow::new()
            .expect("Failed to create ComputerPropertiesWindow");
        render_laps_tab(&window, "Administrator", "", "");
        let copied = Rc::new(RefCell::new(String::from("unchanged")));
        let copied_clone = copied.clone();
        wire_laps_copy_callback(&window, move |value| *copied_clone.borrow_mut() = value);
        window.invoke_copy_laps_clicked();
        assert_eq!(*copied.borrow(), "");
    }
}
