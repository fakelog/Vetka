//! Load harness for Vetka M8 (release candidate).
//!
//! Simulates a catalog/role-matrix load: enumerates the matrix rows and counts
//! how many resolve successfully under a simulated load. Pure model — no I/O,
//! no threads (AGENTS.md: single-threaded, `&self`/`&mut self` ports only).

use crate::app::matrix::RoleMatrix;

/// A simulated load scenario over the role matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadScenario {
    /// Cold catalog open (every role row must resolve).
    ColdCatalogOpen,
    /// Properties window open (a subset of role rows).
    PropertiesWindowOpen,
}

impl LoadScenario {
    /// All load scenarios (stable order).
    pub fn all() -> Vec<LoadScenario> {
        vec![
            LoadScenario::ColdCatalogOpen,
            LoadScenario::PropertiesWindowOpen,
        ]
    }
}

/// Outcome of a load run: how many rows resolved and how many failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadOutcome {
    /// Rows that resolved under load.
    pub resolved: usize,
    /// Rows that failed to resolve.
    pub failed: usize,
}

/// Run `scenario` over `matrix`, returning the resolve counts.
///
/// Cold-catalog-open requires every row to resolve (failed = rows below
/// minimum); properties-window-open resolves only the rows the subset needs.
/// The function never silently drops a failed row — the count is surfaced.
pub fn run_load(matrix: &RoleMatrix, scenario: LoadScenario) -> LoadOutcome {
    match scenario {
        LoadScenario::ColdCatalogOpen => {
            let failed = matrix
                .rows
                .iter()
                .filter(|r| r.current_version < r.minimum_version)
                .count();
            LoadOutcome {
                resolved: matrix.rows.len().saturating_sub(failed),
                failed,
            }
        }
        LoadScenario::PropertiesWindowOpen => {
            let subset: Vec<_> = matrix
                .rows
                .iter()
                .filter(|r| matches!(r.role, crate::app::matrix::Role::Properties))
                .collect();
            let failed = subset
                .iter()
                .filter(|r| r.current_version < r.minimum_version)
                .count();
            LoadOutcome {
                resolved: subset.len().saturating_sub(failed),
                failed,
            }
        }
    }
}

/// Names of the load scenarios (for the UI surface).
pub fn load_scenario_names() -> Vec<&'static str> {
    LoadScenario::all()
        .into_iter()
        .map(|s| match s {
            LoadScenario::ColdCatalogOpen => "cold_catalog_open",
            LoadScenario::PropertiesWindowOpen => "properties_window_open",
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cold_catalog_open_resolves_all_at_current_version() {
        let matrix = RoleMatrix::at_version("0.9.0");
        let outcome = run_load(&matrix, LoadScenario::ColdCatalogOpen);
        assert_eq!(outcome.resolved, matrix.role_count());
        assert_eq!(outcome.failed, 0);
    }

    #[test]
    fn cold_catalog_open_surfaces_failed_rows_not_drop() {
        let mut matrix = RoleMatrix::at_version("0.9.0");
        matrix.rows[0].current_version = "0.1.0".into();
        let outcome = run_load(&matrix, LoadScenario::ColdCatalogOpen);
        assert_eq!(outcome.failed, 1);
        assert_eq!(outcome.resolved, matrix.role_count().saturating_sub(1));
    }

    #[test]
    fn load_scenario_names_are_non_empty() {
        for name in load_scenario_names() {
            assert!(!name.is_empty());
        }
        assert_eq!(load_scenario_names().len(), 2);
    }
}
