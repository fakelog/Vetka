#![allow(dead_code)]
//! Accessibility surface for Vetka M8 (release candidate).
//!
//! Keyboard navigation model + visible focus tokens. This is a pure model
//! (no Slint window, no display): the window controllers consume it. Focus
//! traversal is an explicit ordered list of control names per view; the
//! visible-focus flag is toggled by `toggle_focus_visible` / `set_focus_visible`.
//!
//! No `domain` dependency (this is `app` layer).

use std::collections::HashSet;

/// A named focusable control within a view.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FocusControl {
    /// The control name (stable, used for keyboard targeting).
    pub name: &'static str,
}

/// The keyboard-navigation state for a view.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FocusModel {
    /// Ordered control names in traversal order.
    pub order: Vec<&'static str>,
    /// Index of the focused control in `order` (or `None` when unfocused).
    pub focused: Option<usize>,
    /// Whether the visible focus ring is on.
    pub focus_visible: bool,
}

impl FocusModel {
    /// Build a focus model from a traversal order.
    pub fn from_order(order: Vec<&'static str>) -> Self {
        FocusModel {
            order,
            focused: None,
            focus_visible: false,
        }
    }

    /// Move focus forward (wrapping). Returns the name now focused.
    pub fn focus_next(&mut self) -> Option<&'static str> {
        if self.order.is_empty() {
            return None;
        }
        let next = self.focused.map_or(0, |i| (i + 1) % self.order.len());
        self.focused = Some(next);
        self.order.get(next).copied()
    }

    /// Move focus backward (wrapping). Returns the name now focused.
    pub fn focus_prev(&mut self) -> Option<&'static str> {
        if self.order.is_empty() {
            return None;
        }
        let prev = self
            .focused
            .map_or(self.order.len().saturating_sub(1), |i| {
                (i + self.order.len() - 1) % self.order.len()
            });
        self.focused = Some(prev);
        self.order.get(prev).copied()
    }

    /// Toggle the visible focus ring on/off.
    pub fn toggle_focus_visible(&mut self) -> bool {
        self.focus_visible = !self.focus_visible;
        self.focus_visible
    }

    /// Explicitly set the visible focus ring.
    pub fn set_focus_visible(&mut self, visible: bool) -> bool {
        self.focus_visible = visible;
        self.focus_visible
    }

    /// The set of control names reachable from this model.
    pub fn reachable_controls(&self) -> HashSet<&'static str> {
        self.order.iter().copied().collect()
    }
}

/// Named focus traversal orders for the main catalog views (keyboard nav).
pub fn catalog_focus_order() -> Vec<&'static str> {
    vec![
        "search_edit",
        "tree",
        "catalog_list",
        "new_button",
        "refresh_button",
    ]
}

/// Named focus traversal order for the properties window.
pub fn properties_focus_order() -> Vec<&'static str> {
    vec![
        "section_list",
        "field_editor",
        "apply_button",
        "ok_button",
        "cancel_button",
    ]
}

/// The a11y control set the build declares (for tests / feature-matrix).
pub fn a11y_control_count() -> usize {
    catalog_focus_order().len() + properties_focus_order().len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_next_wraps_around() {
        let mut m = FocusModel::from_order(vec!["a", "b", "c"]);
        assert_eq!(m.focus_next(), Some("a"));
        assert_eq!(m.focus_next(), Some("b"));
        assert_eq!(m.focus_next(), Some("c"));
        assert_eq!(m.focus_next(), Some("a"));
    }

    #[test]
    fn focus_prev_wraps_around() {
        let mut m = FocusModel::from_order(vec!["a", "b", "c"]);
        assert_eq!(m.focus_prev(), Some("c"));
        assert_eq!(m.focus_prev(), Some("b"));
        assert_eq!(m.focus_prev(), Some("a"));
    }

    #[test]
    fn toggle_focus_visible_flips_the_ring() {
        let mut m = FocusModel::from_order(vec!["a"]);
        assert!(m.toggle_focus_visible());
        assert!(!m.toggle_focus_visible());
        assert!(m.set_focus_visible(true));
    }

    #[test]
    fn reachable_controls_cover_declared_names() {
        let m = FocusModel::from_order(catalog_focus_order());
        assert_eq!(m.reachable_controls().len(), catalog_focus_order().len());
        let p = FocusModel::from_order(properties_focus_order());
        assert_eq!(p.reachable_controls().len(), properties_focus_order().len());
    }

    #[test]
    fn a11y_control_count_is_positive() {
        assert!(a11y_control_count() > 0);
    }
}
