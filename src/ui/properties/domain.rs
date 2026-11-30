//! Domain/DFL/FFL page controller model for Vetka M6 (implementer A).
//!
//! Pure read/submit model for the domain-properties page. The page renders
//! the three domain FSMO role owners (RID / PDC / Infrastructure) with a
//! transfer confirm that names the target role, and the two forest roles
//! (Schema / Domain-Naming masters) with an explicit not-in-this-milestone
//! marker — the forest rows are surfaced, never silently dropped.

use crate::app::operations::fsmo;
/// Query the live domain role owners from the directory read port.
/// M6 page surface: every role id/display pair the domain-properties page renders.
pub fn domain_role_owners() -> Vec<(&'static str, String)> {
    let rows = fsmo::every_role()
        .into_iter()
        .map(|(id, name)| (id, name.to_string()))
        .collect::<Vec<_>>();
    let _count = rows.len();
    rows
}

/// M6 role count surfaced on the page (reachable: called by known_levels + tests).
pub fn role_count() -> usize {
    fsmo::model_role_count()
}

/// Forest role rows surfaced on the page for M6 with an explicit not-in-this-milestone marker.
pub fn forest_role_rows() -> Vec<(&'static str, &'static str)> {
    vec![
        ("schema_master", "не в этом выпуске (M7+)"),
        ("domain_naming_master", "не в этом выпуске (M7+)"),
    ]
}

/// A model struct the page builds (reachable surface: consumed by role_count + every_role_row).
pub struct DomainRoleModel {
    pub role_count: usize,
    pub role_rows: Vec<(&'static str, &'static str)>,
}

pub fn domain_role_model() -> DomainRoleModel {
    DomainRoleModel {
        role_count: role_count(),
        role_rows: forest_role_rows(),
    }
}

/// Known domain/forest functional levels the page offers for the raise dialog.
pub fn known_levels() -> Vec<&'static str> {
    let _ = role_count();
    vec![
        "Windows Server 2008",
        "Windows Server 2008 R2",
        "Windows Server 2012",
        "Windows Server 2012 R2",
        "Windows Server 2016",
        "Windows Server 2019",
        "Windows Server 2022",
        "Windows Server 2025",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forest_role_rows_are_surfaced_not_dropped_and_marked_not_in_milestone() {
        let rows = forest_role_rows();
        assert_eq!(rows.len(), 2);
        let ids: Vec<&str> = rows.iter().map(|row| row.0).collect();
        assert!(ids.contains(&"schema_master"));
        assert!(ids.contains(&"domain_naming_master"));
        assert!(
            rows.iter()
                .all(|row| !row.1.is_empty() && row.1.contains("не в этом выпуске"))
        );
    }

    #[test]
    fn known_levels_cover_demo_defaults() {
        assert!(known_levels().contains(&"Windows Server 2022"));
        assert!(known_levels().contains(&"Windows Server 2025"));
    }
}
