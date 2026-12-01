//! Clean-machine reference comparison for Vetka M8 (release candidate).
//!
//! A reference snapshot of a freshly-built machine (catalog + window state) is
//! compared against the live state; any divergence is reported as a named
//! `Divergence`. Pure model: no I/O, no threads.

/// A named divergence between the clean reference and the live state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Divergence {
    /// What diverged (surfaced in the report, never silent).
    pub field: String,
    /// The clean reference value.
    pub expected: String,
    /// The observed live value.
    pub observed: String,
}

/// The clean-machine reference snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CleanReference {
    /// Expected window state name.
    pub window_state: String,
    /// Expected catalog row count.
    pub catalog_rows: usize,
    /// Required roles that must be present on a clean machine.
    pub required_roles: Vec<String>,
}

/// Result of comparing `CleanReference` against the live state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CleanComparison {
    /// True when live state exactly matches the clean reference.
    pub clean: bool,
    /// Divergences (empty iff clean).
    pub divergences: Vec<Divergence>,
}

impl CleanReference {
    /// Build a clean reference for a given window state and catalog size.
    pub fn new(window_state: &str, catalog_rows: usize, required_roles: Vec<String>) -> Self {
        CleanReference {
            window_state: window_state.into(),
            catalog_rows,
            required_roles,
        }
    }

    /// Compare this reference against the live state. Divergences are named
    /// (the offending field surfaces), never dropped.
    pub fn compare(
        &self,
        live_window_state: &str,
        live_catalog_rows: usize,
        live_roles: &[String],
    ) -> CleanComparison {
        let mut divergences = Vec::new();
        if live_window_state != self.window_state {
            divergences.push(Divergence {
                field: "window_state".into(),
                expected: self.window_state.clone(),
                observed: live_window_state.into(),
            });
        }
        if live_catalog_rows != self.catalog_rows {
            divergences.push(Divergence {
                field: "catalog_rows".into(),
                expected: format!("{}", self.catalog_rows),
                observed: format!("{live_catalog_rows}"),
            });
        }
        let missing: Vec<String> = self
            .required_roles
            .iter()
            .filter(|r| !live_roles.iter().any(|l| l == *r))
            .cloned()
            .collect();
        if !missing.is_empty() {
            divergences.push(Divergence {
                field: "required_roles".into(),
                expected: self.required_roles.join(","),
                observed: live_roles.join(","),
            });
        }
        CleanComparison {
            clean: divergences.is_empty(),
            divergences,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_reference_matches_when_identical() {
        let reference = CleanReference::new("catalog", 10, vec!["laps".into()]);
        let comparison = reference.compare("catalog", 10, &["laps".to_string()]);
        assert!(comparison.clean);
        assert!(comparison.divergences.is_empty());
    }

    #[test]
    fn clean_reference_names_divergences() {
        let reference =
            CleanReference::new("properties", 10, vec!["laps".into(), "bitlocker".into()]);
        let comparison = reference.compare("catalog", 8, &["laps".to_string()]);
        assert!(!comparison.clean);
        assert_eq!(
            comparison
                .divergences
                .iter()
                .map(|d| d.field.clone())
                .collect::<Vec<_>>(),
            vec!["window_state", "catalog_rows", "required_roles"]
        );
    }

    #[test]
    fn clean_reference_catalog_rows_diverges_observed_not_expected() {
        let reference = CleanReference::new("catalog", 8, vec![]);
        let comparison = reference.compare("catalog", 10, &[]);
        let row_divergence = comparison
            .divergences
            .iter()
            .find(|d| d.field == "catalog_rows")
            .expect("row divergence must be named");
        assert_eq!(row_divergence.expected, "8");
        assert_eq!(row_divergence.observed, "10");
    }
}
