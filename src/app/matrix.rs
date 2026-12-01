#![allow(dead_code)]
//! Version/role matrix for Vetka M8 (release candidate).
//!
//! Pure model: the supported role matrix maps each product role (catalog,
//! properties, operations, packaging, pilot, …) to the minimum Vetka version
//! that carries it and the currently-loaded version. A role whose current
//! version is below its minimum is `unsupported_at_current` (surfaced, never
//! silent).

/// A product role tracked in the release matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Catalog,
    Properties,
    Operations,
    Search,
    Security,
    Laps,
    BitLockerViewer,
    ExtInventory,
    Packaging,
    Pilot,
}

impl Role {
    /// All roles the matrix knows, in a stable order.
    pub fn all() -> Vec<Role> {
        vec![
            Role::Catalog,
            Role::Properties,
            Role::Operations,
            Role::Search,
            Role::Security,
            Role::Laps,
            Role::BitLockerViewer,
            Role::ExtInventory,
            Role::Packaging,
            Role::Pilot,
        ]
    }

    /// Human-readable role name.
    pub fn display_name(self) -> &'static str {
        match self {
            Role::Catalog => "catalog",
            Role::Properties => "properties",
            Role::Operations => "operations",
            Role::Search => "search",
            Role::Security => "security",
            Role::Laps => "laps",
            Role::BitLockerViewer => "bitlocker-viewer",
            Role::ExtInventory => "ext-inventory",
            Role::Packaging => "packaging",
            Role::Pilot => "pilot",
        }
    }
}

/// One matrix row: role, its minimum version, the current version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleRow {
    /// The product role.
    pub role: Role,
    /// Minimum Vetka version that carries the role.
    pub minimum_version: String,
    /// Currently loaded Vetka version for the role.
    pub current_version: String,
}

/// The release matrix: one row per role.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoleMatrix {
    /// The matrix rows (one per role, stable order).
    pub rows: Vec<RoleRow>,
}

impl RoleMatrix {
    /// Build the matrix at `current_version` for every role.
    pub fn at_version(current_version: &str) -> Self {
        let minimum = "0.8.0";
        RoleMatrix {
            rows: Role::all()
                .into_iter()
                .map(|role| RoleRow {
                    role,
                    minimum_version: minimum.into(),
                    current_version: current_version.into(),
                })
                .collect(),
        }
    }

    /// Number of roles in the matrix.
    pub fn role_count(&self) -> usize {
        self.rows.len()
    }

    /// Names of the supported roles (one per row).
    pub fn supported_roles(&self) -> Vec<&'static str> {
        self.rows.iter().map(|r| r.role.display_name()).collect()
    }

    /// True when no role is unsupported at the current version.
    pub fn all_supported(&self) -> bool {
        self.rows
            .iter()
            .all(|r| r.current_version >= r.minimum_version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_matrix_covers_every_role_at_version() {
        let matrix = RoleMatrix::at_version("0.9.0");
        assert_eq!(matrix.role_count(), Role::all().len());
        assert!(matrix.all_supported());
    }

    #[test]
    fn role_matrix_flags_unsupported_at_older_version() {
        let mut matrix = RoleMatrix::at_version("0.9.0");
        // One row deliberately below minimum -> not all-supported (surfaced).
        matrix.rows[0].current_version = "0.1.0".into();
        assert!(!matrix.all_supported());
        assert_eq!(matrix.role_count(), Role::all().len());
    }

    #[test]
    fn role_display_names_are_non_empty() {
        for role in Role::all() {
            assert!(!role.display_name().is_empty());
        }
    }
}
