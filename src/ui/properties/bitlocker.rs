//! BitLocker recovery-key tab renderer for Vetka M7 (implementer B).
//!
//! Drives the BitLocker section of `ComputerPropertiesWindow` (the key list,
//! selected-index and show-key controls already declared in
//! `ui/properties/computer_properties.slint`).
//!
//! Inward layer boundary: this module is `ui/properties/*` and therefore must
//! NOT depend on `domain`. It receives only plain values (a list of
//! `BitlockerKeyItem` model rows already built by the caller) and a show-key
//! flag, never an `Entry` or `AdAttributes`. The provider resolution of the
//! recovery keys lives in `app::operations::bitlocker` (the `app` layer),
//! which is the only layer `ui` may depend on.

use slint::{ModelRc, VecModel};
use std::rc::Rc;

/// Render the BitLocker tab fields of an already-constructed
/// `ComputerPropertiesWindow`.
///
/// `keys` is the already-resolved list of recovery-key rows (plain model
/// value, not a domain type). `selected_idx` is the initial selected key
/// index and `show_key` the initial visibility flag. The reveal path itself
/// is driven inline by the slint declaration (`clicked => { root.show_bitlocker_key = !root.show_bitlocker_key; }`),
/// so no Rust callback is required; the renderer only seeds the model and
/// the defaults (never a silent no-op — the list is always populated).
pub fn render_bitlocker_tab(
    window: &crate::ui::properties::ComputerPropertiesWindow,
    keys: Vec<crate::ui::properties::BitlockerKeyItem>,
    selected_idx: i32,
    show_key: bool,
) {
    window.set_bitlocker_keys(ModelRc::from(Rc::new(VecModel::from(keys))));
    window.set_selected_bitlocker_idx(selected_idx);
    window.set_show_bitlocker_key(show_key);
}

/// Return the BitLocker tab index within the computer properties section list.
///
/// The section list in `computer_properties.slint` declares "BitLocker" at
/// index 6 (0-based: Общие=0, ОС=1, Член групп=2, Размещение=3, Управление=4,
/// LAPS=5, BitLocker=6, Объект=7, Безопасность=8, Редактор атрибутов=9).
pub const BITLOCKER_TAB_INDEX: usize = 6;

#[cfg(test)]
mod tests {
    use super::*;
    use slint::Model;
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

    fn key_item(key_id: &str, recovery_password: &str) -> crate::ui::properties::BitlockerKeyItem {
        crate::ui::properties::BitlockerKeyItem {
            key_id: key_id.into(),
            recovery_password: recovery_password.into(),
            created_date: "2024-03-10 14:00:00".into(),
        }
    }

    #[test]
    fn bitlocker_tab_index_is_the_bitlocker_section() {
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
        assert_eq!(sections[BITLOCKER_TAB_INDEX], "BitLocker");
    }

    #[test]
    fn bitlocker_renderer_sets_keys_and_default_visibility() {
        headless_platform();
        let window = crate::ui::properties::ComputerPropertiesWindow::new()
            .expect("Failed to create ComputerPropertiesWindow");
        let keys = vec![
            key_item(
                "{4A8C9132-72B9-459E-9D1B-87361284E1A9}",
                "123456-789012-345678-901234-567890-123456-789012-345678",
            ),
            key_item(
                "{9F1B2C3D-4E5F-6A7B-8C9D-0E1F2A3B4C5D}",
                "987654-321098-765432-109876-543210-987654-321098-765432",
            ),
        ];
        render_bitlocker_tab(&window, keys.clone(), -1, false);
        let model = window.get_bitlocker_keys();
        assert_eq!(model.row_count(), 2);
        assert_eq!(window.get_selected_bitlocker_idx(), -1);
        assert!(!window.get_show_bitlocker_key());
    }

    #[test]
    fn bitlocker_multi_key_renderer_keeps_more_than_one_recovery_password() {
        headless_platform();
        let window = crate::ui::properties::ComputerPropertiesWindow::new()
            .expect("Failed to create ComputerPropertiesWindow");
        let keys = vec![
            key_item(
                "{4A8C9132-72B9-459E-9D1B-87361284E1A9}",
                "123456-789012-345678-901234-567890-123456-789012-345678",
            ),
            key_item(
                "{9F1B2C3D-4E5F-6A7B-8C9D-0E1F2A3B4C5D}",
                "987654-321098-765432-109876-543210-987654-321098-765432",
            ),
        ];
        render_bitlocker_tab(&window, keys, -1, false);
        let model = window.get_bitlocker_keys();
        let rows: Vec<String> = (0..model.row_count())
            .map(|i| model.row_data(i).unwrap().recovery_password.to_string())
            .collect();
        assert_eq!(
            rows.len(),
            2,
            "multi-key volume must keep >1 recovery password"
        );
        assert!(rows.iter().all(|r| !r.is_empty()));
    }
}
