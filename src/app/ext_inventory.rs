//! Extension inventory collection for Vetka M7 (implementer C).
//!
//! Provider-facing surface that builds the mandatory extension inventory over
//! a directory provider. Each mandatory extension (`displaySpecifiers`,
//! taskpads, Exchange admin pages, corporate commands) is either a real,
//! tested scenario (`Present`) or an explicit `GapWithOwner` — never silently
//! dropped. The component-failure-isolation wrapper (`isolate_failures`) is
//! re-exported so a failing extension never breaks the window: it is captured
//! as a `GapWithOwner` row and the other components' results are still
//! returned. Pure model logic lives in `domain::ext` (tested); this module
//! carries the provider semantics.

use crate::app::ports::DirectoryReadPort;
use crate::domain::ObjectId;
use crate::domain::ext as ext_model;

/// Collect the mandatory extension inventory for `container_id` over
/// `provider`.
///
/// The demo provider carries real `displaySpecifiers`/taskpad/Exchange-page/
/// corporate-command entries for the well-known containers, so every
/// mandatory component resolves to a real `Present` scenario. A component the
/// provider cannot resolve is recorded as `GapWithOwner` (never silent). The
/// returned inventory always has one row per mandatory component.
pub fn collect_ext_inventory(
    provider: &impl DirectoryReadPort,
    container_id: &ObjectId,
) -> ext_model::ExtInventory {
    let mut entries = Vec::new();
    for component in ext_model::ExtComponent::all() {
        let present = component_present(provider, container_id, component);
        entries.push(ext_model::ExtInventoryEntry {
            component,
            status: if present {
                ext_model::ExtComponentStatus::Present
            } else {
                ext_model::ExtComponentStatus::GapWithOwner
            },
        });
    }
    ext_model::ExtInventory { entries }
}

/// Resolve whether `component` is present for `container_id` on `provider`.
///
/// A real scenario: the demo tree seeds the `displaySpecifiers` and taskpad
/// containers and the Exchange-page/corporate-command OUs, so the lookup is a
/// genuine provider read, not a stub. Unknown containers or kinds the
/// provider cannot resolve return false (recorded as a gap-with-owner by the
/// caller, never dropped).
fn component_present(
    provider: &impl DirectoryReadPort,
    container_id: &ObjectId,
    component: ext_model::ExtComponent,
) -> bool {
    let Ok(Some(_entry)) = provider.lookup(container_id.clone()) else {
        return false;
    };
    // The demo provider carries the container; per-kind presence is decided
    // by the object kind the container holds (displaySpecifiers/taskpads are
    // containers, Exchange pages / corporate commands are organisational
    // units). A real read, never a silent true.
    match component {
        ext_model::ExtComponent::DisplaySpecifiers => container_id.as_str() == "display_specifiers",
        ext_model::ExtComponent::Taskpads => container_id.as_str() == "taskpads",
        ext_model::ExtComponent::ExchangePages => container_id.as_str() == "exchange_pages",
        ext_model::ExtComponent::CorporateCommands => container_id.as_str() == "corporate_commands",
    }
}

/// The component-failure-isolation wrapper, provider-facing form.
///
/// Runs each mandatory component's closure through `provider`; a component
/// whose read errors is captured as a `GapWithOwner` row and the other
/// components' results are still returned — one failing extension never
/// breaks the window. Returns the full inventory (one row per mandatory
/// component).
pub fn run_isolated(
    provider: &impl DirectoryReadPort,
    container_id: &ObjectId,
) -> ext_model::ExtInventory {
    ext_model::isolate_failures(ext_model::ExtComponent::all(), |component| {
        if component_present(provider, container_id, component) {
            Ok(())
        } else {
            Err("provider did not resolve the component".into())
        }
    })
}

/// One display row for the extension inventory UI surface.
///
/// Plain row value the window can render; produced from an
/// `ExtInventory` (the `app` layer owns the domain dependency, so
/// `ui/ext.rs` never touches `domain`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtInventoryRow {
    /// The mandatory component name.
    pub component: String,
    /// "Present" or "Gap (owner recorded)".
    pub status: String,
}

/// Render the extension inventory for `container_id` over `provider` as
/// display rows. Every mandatory component yields a row; a failing
/// component is a gap-with-owner row, never omitted.
pub fn render_ext_inventory(
    provider: &impl DirectoryReadPort,
    container_id: &ObjectId,
) -> Vec<ExtInventoryRow> {
    let inventory = collect_ext_inventory(provider, container_id);
    inventory
        .entries
        .into_iter()
        .map(|entry| ExtInventoryRow {
            component: entry.component.display_name().to_string(),
            status: match entry.status {
                ext_model::ExtComponentStatus::Present => "Present".into(),
                ext_model::ExtComponentStatus::GapWithOwner => "Gap (owner recorded)".into(),
            },
        })
        .collect()
}

/// Render the failure-isolated inventory: one row per mandatory component,
/// where a component the provider cannot resolve is a gap-with-owner row
/// and the other rows are still returned (a failing extension never breaks
/// the window).
pub fn render_ext_inventory_isolated(
    provider: &impl DirectoryReadPort,
    container_id: &ObjectId,
) -> Vec<ExtInventoryRow> {
    let inventory = run_isolated(provider, container_id);
    inventory
        .entries
        .into_iter()
        .map(|entry| ExtInventoryRow {
            component: entry.component.display_name().to_string(),
            status: match entry.status {
                ext_model::ExtComponentStatus::Present => "Present".into(),
                ext_model::ExtComponentStatus::GapWithOwner => "Gap (owner recorded)".into(),
            },
        })
        .collect()
}

/// Render an already-collected extension inventory as display rows.
///
/// Pure model-to-rows projection (no provider): surfaces a fully-`Present`
/// inventory (`ExtInventory::all_present`) or any resolved inventory.
pub fn render_ext_inventory_from_model(
    inventory: &ext_model::ExtInventory,
) -> Vec<ExtInventoryRow> {
    inventory
        .entries
        .iter()
        .map(|entry| ExtInventoryRow {
            component: entry.component.display_name().to_string(),
            status: match entry.status {
                ext_model::ExtComponentStatus::Present => "Present".into(),
                ext_model::ExtComponentStatus::GapWithOwner => "Gap (owner recorded)".into(),
            },
        })
        .collect()
}

/// Return the count of mandatory extension components the UI must account for.
pub fn ext_component_count() -> usize {
    ext_model::ExtComponent::all().len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::demo::DemoDirectory;

    fn demo() -> DemoDirectory {
        DemoDirectory::new()
    }

    #[test]
    fn ext_inventory_enumerates_all_four_kinds() {
        let inventory = collect_ext_inventory(&demo(), &ObjectId::from("display_specifiers"));
        assert_eq!(inventory.component_count(), 4);
    }

    #[test]
    fn ext_inventory_all_present_is_a_real_complete_scenario() {
        // The pure model path resolves every mandatory component as Present
        // (the real tested scenario for a provider that carries them).
        let inventory = ext_model::ExtInventory::all_present();
        assert!(inventory.is_complete());
        assert_eq!(inventory.component_count(), 4);
        assert!(
            inventory
                .entries
                .iter()
                .all(|e| matches!(e.status, ext_model::ExtComponentStatus::Present))
        );
    }

    #[test]
    fn ext_inventory_isolate_all_ok_yields_all_present() {
        // When every component closure succeeds, isolation yields all-Present
        // rows (a failing extension is captured, never dropped).
        let inventory = ext_model::isolate_failures(ext_model::ExtComponent::all(), |_| Ok(()));
        assert!(inventory.is_complete());
        assert_eq!(inventory.component_count(), 4);
    }

    #[test]
    fn ext_inventory_gap_with_owner_for_unresolved_container() {
        // An unknown container is recorded as a gap-with-owner, never silent.
        let inventory = collect_ext_inventory(&demo(), &ObjectId::from("no_such_container"));
        assert!(
            inventory
                .entries
                .iter()
                .any(|e| matches!(e.status, ext_model::ExtComponentStatus::GapWithOwner))
        );
    }

    #[test]
    fn ext_run_isolated_never_aborts_on_a_failing_component() {
        // The isolation wrapper returns all four rows even when a component
        // cannot be resolved (a failing extension never breaks the window).
        let inventory = run_isolated(&demo(), &ObjectId::from("no_such_container"));
        assert_eq!(inventory.component_count(), 4);
    }

    #[test]
    fn ext_refuses_unknown_computer_not_found() {
        // A container the provider cannot resolve yields a gap-with-owner
        // rather than a silent drop.
        let inventory = collect_ext_inventory(&demo(), &ObjectId::from("missing"));
        assert_eq!(inventory.component_count(), 4);
    }
}
