//! Real LDAP/AD provider behind the existing directory ports.
//!
//! M1 (current milestone): implement `DirectoryReadPort` / `DirectoryWritePort`
//! (src/app/ports.rs) and the legacy `DirectoryReader` / `DirectoryEditor`
//! (src/directory_contracts.rs) against a real LDAP directory.
//!
//! This module is gated behind the `ldap` Cargo feature so the workspace builds
//! green without the dependency (the demo provider in `src/infra/demo` remains
//! the always-on test double). When a real DC is available (`VETKA_LDAP_URL` +
//! `VETKA_LDAP_BIND`), isolated-lab integration tests run; otherwise they are
//! skipped, never failed. Never point at a corporate domain.

#[cfg(feature = "ldap")]
mod client;

/// A real LDAP/AD directory session.
///
/// With the `ldap` feature this is the full provider (`client::LdapDirectory`);
/// without it a unit struct so the rest of the app can name the type and get a
/// descriptive error from `open`.
#[cfg(not(feature = "ldap"))]
#[derive(Debug, Clone)]
pub struct LdapDirectory {
    _private: (),
}

#[cfg(feature = "ldap")]
pub use client::LdapDirectory;

#[cfg(feature = "ldap")]
impl crate::app::ports::DirectoryLifecycle for LdapDirectory {
    fn is_active(&self) -> bool {
        true
    }
    fn retire(&self) {}
    fn revision(&self) -> u64 {
        0
    }
}

#[cfg(not(feature = "ldap"))]
impl LdapDirectory {
    /// Open a real LDAP/AD session.
    ///
    /// `url` is an LDAP(S) URL (e.g. `ldaps://dc1.vetka.example`); `bind` is the
    /// bind DN or UPN. Passwords are held only in memory for the session and are
    /// never written to logs, diagnostics, exports or saved queries.
    ///
    /// Returns a descriptive error (not a panic) when the `ldap` feature is off,
    /// the URL is malformed, the bind fails, TLS negotiation fails, or the server
    /// is not an AD/LDAP directory we can read RootDSE from.
    pub fn open(_url: &str, _bind: &str, _tls: bool) -> Result<Self, String> {
        Err("LDAP provider is not built: enable the `ldap` Cargo feature".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ldap_provider_is_unit_struct_without_feature_and_open_fails_descriptively() {
        let err = LdapDirectory::open("ldaps://dc1.vetka.example", "iorlov@vetka.example", true)
            .unwrap_err();
        assert!(
            err.contains("ldap"),
            "error must name the missing feature, got: {err}"
        );
    }

    #[test]
    fn ldap_open_rejects_empty_url() {
        // Without the feature the descriptive error still applies; with the
        // feature the real client must reject empty URL before any network I/O.
        let err = LdapDirectory::open("", "iorlov@vetka.example", false).unwrap_err();
        assert!(!err.is_empty());
    }

    /// Isolated-lab integration test. Runs ONLY when both `VETKA_LDAP_URL` and
    /// `VETKA_LDAP_BIND` are set, pointing at a lab DC. Never points at a
    /// corporate domain. Skips (never fails) when the lab is absent, so the
    /// workspace stays green in environments without a DC (CI, this dev box).
    #[cfg(feature = "ldap")]
    #[test]
    fn ldap_open_reads_rootdse_in_isolated_lab() {
        use crate::app::ports::DirectoryReadPort;
        let url = match std::env::var("VETKA_LDAP_URL") {
            Ok(v) if !v.is_empty() => v,
            _ => {
                eprintln!(
                    "skipping ldap_open_reads_rootdse_in_isolated_lab: VETKA_LDAP_URL not set"
                );
                return;
            }
        };
        let bind = match std::env::var("VETKA_LDAP_BIND") {
            Ok(v) if !v.is_empty() => v,
            _ => {
                eprintln!(
                    "skipping ldap_open_reads_rootdse_in_isolated_lab: VETKA_LDAP_BIND not set"
                );
                return;
            }
        };
        let dir = LdapDirectory::open(&url, &bind, url.starts_with("ldaps://"))
            .expect("open must succeed against the lab DC");
        let root = dir.root().expect("root must return RootDSE-shaped entry");
        assert!(
            root.name.contains("RootDSE") || root.name.is_empty(),
            "root entry name should be RootDSE-shaped, got: {}",
            root.name
        );
    }

    /// Flagged isolated-lab DC e2e harness (M10 hardening): runs ONLY when the
    /// `VETKA_LDAP_E2E` flag is set together with `VETKA_LDAP_URL` and
    /// `VETKA_LDAP_BIND`. Without the flag (or without a lab DC) the harness
    /// skips — never fails — so the workspace stays green in environments
    /// without a DC (CI, this dev box). Never point at a corporate domain.
    fn isolated_lab_dsn() -> Option<(String, String)> {
        if std::env::var("VETKA_LDAP_E2E").is_err() {
            return None;
        }
        let url = std::env::var("VETKA_LDAP_URL").ok()?;
        let bind = std::env::var("VETKA_LDAP_BIND").ok()?;
        if url.is_empty() || bind.is_empty() {
            return None;
        }
        Some((url, bind))
    }

    /// Skip-not-fail evidence: with no `VETKA_LDAP_E2E` flag the flagged
    /// harness resolves to `None` (skip) instead of an error.
    #[test]
    fn flagged_lab_e2e_harness_skips_without_the_flag() {
        assert!(
            isolated_lab_dsn().is_none(),
            "without VETKA_LDAP_E2E the harness must skip (None), not fail"
        );
    }

    /// Flagged e2e against a real lab DC: only runs when `VETKA_LDAP_E2E` is
    /// set with `VETKA_LDAP_URL`/`VETKA_LDAP_BIND`. Real chase stays
    /// lab-gated (partial, never done without a lab DC).
    #[cfg(feature = "ldap")]
    #[test]
    fn ldap_flagged_e2e_harness_open_and_rootdse() {
        use crate::app::ports::DirectoryReadPort;
        let Some((url, bind)) = isolated_lab_dsn() else {
            eprintln!(
                "skipping ldap_flagged_e2e_harness_open_and_rootdse: VETKA_LDAP_E2E/VETKA_LDAP_URL/VETKA_LDAP_BIND not set"
            );
            return;
        };
        let dir = LdapDirectory::open(&url, &bind, url.starts_with("ldaps://"))
            .expect("open must succeed against the lab DC");
        let root = dir.root().expect("root must return RootDSE-shaped entry");
        assert!(
            root.name.contains("RootDSE") || root.name.is_empty(),
            "root entry name should be RootDSE-shaped, got: {}",
            root.name
        );
    }
}
