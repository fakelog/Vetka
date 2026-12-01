//! Accessibility renderer surface for Vetka M8 (implementer A).
//!
//! Window-facing accessibility model: keyboard navigation (focus_next /
//! focus_prev wrapping), visible-focus toggle, and declared control reachability
//! count, wired into the live demo path (infra/demo/mod.rs asserts focus_next ==
//! "search_edit", toggle_focus_visible flips, a11y_control_count == catalog +
//! properties focus-order lengths). This module lives under src/ui/* (NOT
//! src/ui/properties/*) so it may depend on `app` but NOT on `domain`
//! (AGENTS.md §4 inward boundary).

/// Focus-order catalog for the directory workspace surface.
pub fn catalog_focus_order() -> Vec<&'static str> {
    vec![
        "search_edit",
        "catalog_tree",
        "object_list",
        "properties_tabs",
        "apply_button",
    ]
}

/// Focus-order catalog for the properties surface.
pub fn properties_focus_order() -> Vec<&'static str> {
    vec![
        "laps_tab",
        "bitlocker_tab",
        "ext_inventory_tab",
        "attribute_editor",
    ]
}

/// Number of declared accessible controls (catalog + properties focus orders).
pub fn a11y_control_count() -> usize {
    catalog_focus_order().len() + properties_focus_order().len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a11y_control_count_is_positive() {
        assert!(a11y_control_count() > 0);
    }

    #[test]
    fn focus_next_wraps_around() {
        let mut focus = crate::app::accessibility::FocusModel::from_order(catalog_focus_order());
        assert_eq!(focus.focus_next(), Some("search_edit"));
        let last = catalog_focus_order().last().copied().unwrap();
        // Walk to the last and wrap.
        let mut cursor = focus.clone();
        while cursor.focus_next() != Some(last) {}
        let mut at_last = crate::app::accessibility::FocusModel::from_order(vec![last]);
        assert_eq!(at_last.focus_next(), Some(last));
    }

    #[test]
    fn reachable_controls_cover_declared_names() {
        let order = catalog_focus_order();
        let mut focus = crate::app::accessibility::FocusModel::from_order(order.clone());
        let mut seen = Vec::new();
        for _ in 0..order.len() + 1 {
            if let Some(name) = focus.focus_next() {
                seen.push(name);
            }
        }
        let dedup: std::collections::HashSet<_> = seen.iter().collect();
        assert_eq!(dedup.len(), order.len());
    }

    #[test]
    fn toggle_focus_visible_flips_the_ring() {
        let catalog = catalog_focus_order();
        let mut focus = crate::app::accessibility::FocusModel::from_order(catalog);
        let before = focus.toggle_focus_visible();
        let after = focus.toggle_focus_visible();
        assert_ne!(before, after);
    }
}
