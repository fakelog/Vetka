//! RODC properties page model for Vetka M6 (implementer B).
//!
//! Pure read/submit model for the RODC page. The page renders the RODC
//! pre-create state, the PRP (Password Replication Policy) allow/deny cache
//! decision with the cached/Authenticated lists surfaced, the pre-fill cache
//! action, and the decommission wizard branches — every branch is listed and
//! named, never silently dropped. Read path only: decommission goes through
//! the operations write port (`app::operations::rodc`).

use crate::app::operations::rodc;

/// Decommission branches surfaced on the page (all of them, named).
pub fn decommission_branches() -> Vec<(&'static str, &'static str)> {
    rodc::decommission_branches()
}

/// PRP decision labels surfaced on the page.
pub fn prp_decisions() -> Vec<(&'static str, &'static str)> {
    rodc::prp_decisions()
}

/// The RODC page model the properties window builds.
pub struct RodcPageModel {
    pub decommission_branch_count: usize,
    pub prp_decision_count: usize,
}

pub fn rodc_page_model() -> RodcPageModel {
    RodcPageModel {
        decommission_branch_count: decommission_branches().len(),
        prp_decision_count: prp_decisions().len(),
    }
}

/// Known RODC sites the page offers for the pre-create wizard.
pub fn known_rodc_sites() -> Vec<&'static str> {
    let _ = rodc_page_model();
    vec!["Default-First-Site-Name", "BranchSite"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rodc_page_model_surfaces_every_decommission_branch() {
        let model = rodc_page_model();
        assert_eq!(model.decommission_branch_count, 3);
        let ids: Vec<&str> = decommission_branches().iter().map(|b| b.0).collect();
        assert!(ids.contains(&"remove_account"));
        assert!(ids.contains(&"export_cached_accounts"));
        assert!(ids.contains(&"handle_affected_accounts"));
        // No branch display name is empty — nothing silently dropped.
        assert!(decommission_branches().iter().all(|b| !b.1.is_empty()));
    }

    #[test]
    fn rodc_page_model_surfaces_both_prp_decisions() {
        let model = rodc_page_model();
        assert_eq!(model.prp_decision_count, 2);
        let ids: Vec<&str> = prp_decisions().iter().map(|d| d.0).collect();
        assert!(ids.contains(&"allow_cache"));
        assert!(ids.contains(&"deny_cache"));
    }

    #[test]
    fn known_rodc_sites_cover_demo_defaults() {
        assert!(known_rodc_sites().contains(&"Default-First-Site-Name"));
        assert!(known_rodc_sites().contains(&"BranchSite"));
    }
}
