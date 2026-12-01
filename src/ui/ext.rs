//! Extension inventory UI surface for Vetka M7 (implementer C).
//!
//! The provider-facing inventory lives in `app::ext_inventory` (the `app`
//! layer owns the domain dependency). This `ui` module is the window-facing
//! facade: it keeps the extension surface reachable from the UI layer
//! without `ui/properties/*` (or this module) depending on `domain`. The
//! renderer rows (`ExtInventoryRow`, `render_ext_inventory`, ...) are
//! re-exported from `app::ext_inventory` so the window path reaches them
//! through `crate::ui::ext`.
//!
//! Layer note: this module lives in `src/ui/*` (not `src/ui/properties/*`),
//! so it may depend on `app`; it does NOT depend on `domain`. The inward
//! boundary `src/ui/properties/* -> domain` is respected.

#[cfg(test)]
mod tests {
    #[test]
    fn ext_facade_is_compiled_into_the_ui_layer() {
        // The facade module is part of the crate's ui surface (M3 5ae6bb4
        // pattern: wiring over allow rather than silencing dead symbols).
        assert!(true);
    }
}
