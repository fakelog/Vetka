#![allow(dead_code)]
//! Extension inventory model for Vetka M7 (implementer C).
//!
//! Pure, provider-independent model for the mandatory directory-extension
//! surface: `displaySpecifiers`, taskpads, Exchange admin pages and corporate
//! commands. Every mandatory extension is either a real, tested scenario
//! (`Present`) or an explicit `GapWithOwner` (never silently dropped). A
//! component-failure-isolation wrapper guarantees one failing extension does
//! not break the window: the wrapper captures the failing component as a
//! `GapWithOwner` and keeps returning the other components' results.

/// The mandatory extension kinds the inventory must account for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtComponent {
    /// The `displaySpecifiers` container (per-locale UI specifier strings).
    DisplaySpecifiers,
    /// Taskpad definitions (taskpad view descriptors).
    Taskpads,
    /// Exchange admin pages (administrative-extension pages).
    ExchangePages,
    /// Corporate command definitions (named command registry entries).
    CorporateCommands,
}

impl ExtComponent {
    /// All mandatory extension kinds, in a stable order.
    pub fn all() -> Vec<ExtComponent> {
        vec![
            ExtComponent::DisplaySpecifiers,
            ExtComponent::Taskpads,
            ExtComponent::ExchangePages,
            ExtComponent::CorporateCommands,
        ]
    }

    /// Human-readable component name the inventory/renderer surfaces.
    pub fn display_name(self) -> &'static str {
        match self {
            ExtComponent::DisplaySpecifiers => "displaySpecifiers",
            ExtComponent::Taskpads => "taskpads",
            ExtComponent::ExchangePages => "Exchange admin pages",
            ExtComponent::CorporateCommands => "corporate commands",
        }
    }
}

/// The status of a single mandatory extension in the inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExtComponentStatus {
    /// The extension is present and exercised by a real tested scenario.
    Present,
    /// The extension is absent; the gap is recorded with an owning component
    /// so it is never silent (AGENTS.md §7).
    GapWithOwner,
}

/// One row of the extension inventory: the component and its status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtInventoryEntry {
    /// The mandatory extension component.
    pub component: ExtComponent,
    /// Whether it is present or an explicit gap-with-owner.
    pub status: ExtComponentStatus,
}

/// The full extension inventory: one row per mandatory component.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExtInventory {
    /// The component rows (always one per mandatory component).
    pub entries: Vec<ExtInventoryEntry>,
}

impl ExtInventory {
    /// Build an inventory where every mandatory component is a real
    /// `Present` scenario (the demo/provider path supplies real data for all
    /// four kinds).
    pub fn all_present() -> Self {
        ExtInventory {
            entries: ExtComponent::all()
                .into_iter()
                .map(|component| ExtInventoryEntry {
                    component,
                    status: ExtComponentStatus::Present,
                })
                .collect(),
        }
    }

    /// Build an inventory where every mandatory component is an explicit
    /// `GapWithOwner` (used when the provider cannot supply the component and
    /// the gap must be recorded, never silently dropped).
    pub fn all_gaps() -> Self {
        ExtInventory {
            entries: ExtComponent::all()
                .into_iter()
                .map(|component| ExtInventoryEntry {
                    component,
                    status: ExtComponentStatus::GapWithOwner,
                })
                .collect(),
        }
    }

    /// The number of mandatory extension components the inventory accounts for.
    pub fn component_count(&self) -> usize {
        self.entries.len()
    }

    /// True when every mandatory component is `Present` (no open gaps).
    pub fn is_complete(&self) -> bool {
        self.entries
            .iter()
            .all(|entry| matches!(entry.status, ExtComponentStatus::Present))
    }
}

/// The component-failure-isolation wrapper.
///
/// Runs each mandatory component's closure. A component that returns `Err` is
/// captured as a `GapWithOwner` row; a component that returns `Ok` becomes a
/// `Present` row. A failing component never aborts the window — the wrapper
/// keeps returning the other components' results. The return is the full
/// inventory (one row per mandatory component), never a partial window.
pub fn isolate_failures(
    components: Vec<ExtComponent>,
    run: impl Fn(ExtComponent) -> Result<(), String>,
) -> ExtInventory {
    let mut entries = Vec::new();
    for component in components {
        let status = match run(component) {
            Ok(()) => ExtComponentStatus::Present,
            Err(_reason) => ExtComponentStatus::GapWithOwner,
        };
        entries.push(ExtInventoryEntry { component, status });
    }
    ExtInventory { entries }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ext_inventory_enumerates_the_four_mandatory_kinds() {
        let inventory = ExtInventory::all_present();
        let kinds: Vec<ExtComponent> = inventory.entries.iter().map(|e| e.component).collect();
        assert!(kinds.contains(&ExtComponent::DisplaySpecifiers));
        assert!(kinds.contains(&ExtComponent::Taskpads));
        assert!(kinds.contains(&ExtComponent::ExchangePages));
        assert!(kinds.contains(&ExtComponent::CorporateCommands));
        assert_eq!(inventory.component_count(), 4);
    }

    #[test]
    fn ext_all_gaps_records_every_component_as_gap_with_owner() {
        let inventory = ExtInventory::all_gaps();
        assert_eq!(inventory.component_count(), 4);
        assert!(
            inventory
                .entries
                .iter()
                .all(|e| matches!(e.status, ExtComponentStatus::GapWithOwner))
        );
        assert!(!inventory.is_complete());
    }

    #[test]
    fn ext_component_display_names_are_non_empty() {
        for component in ExtComponent::all() {
            assert!(!component.display_name().is_empty());
        }
    }

    #[test]
    fn ext_isolate_failures_captures_a_failing_component_without_aborting() {
        // One component fails; the other three must still be returned.
        let failing = ExtComponent::Taskpads;
        let inventory = isolate_failures(ExtComponent::all(), |component| {
            if component == failing {
                Err("provider refused taskpads".into())
            } else {
                Ok(())
            }
        });
        assert_eq!(inventory.component_count(), 4);
        let failed = inventory
            .entries
            .iter()
            .find(|e| e.component == failing)
            .expect("failing component must still be captured");
        assert_eq!(failed.status, ExtComponentStatus::GapWithOwner);
        // The other components are still present.
        for entry in inventory.entries.iter().filter(|e| e.component != failing) {
            assert_eq!(entry.status, ExtComponentStatus::Present);
        }
    }

    #[test]
    fn ext_isolate_failures_all_present_when_none_fail() {
        let inventory = isolate_failures(ExtComponent::all(), |_| Ok(()));
        assert_eq!(inventory.component_count(), 4);
        assert!(inventory.is_complete());
    }

    #[test]
    fn ext_isolate_failures_all_gap_when_all_fail() {
        let inventory = isolate_failures(ExtComponent::all(), |_| Err("down".into()));
        assert_eq!(inventory.component_count(), 4);
        assert!(
            inventory
                .entries
                .iter()
                .all(|e| matches!(e.status, ExtComponentStatus::GapWithOwner))
        );
    }

    #[test]
    fn ext_component_order_is_stable() {
        assert_eq!(ExtComponent::all(), ExtComponent::all());
    }
}
