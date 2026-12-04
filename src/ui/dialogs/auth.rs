//! Auth dialog render surface: turns the app-layer auth session surface
//! (`AuthSession`/`AuthRowView`) into the auth row the title bar renders, and
//! renders the env-gated TLS prerequisite refusal.
//!
//! Render surface only — no `domain`/`infra` dependency (inward layer
//! boundary, AGENTS.md §4): the row is read through the app-layer surface.
//! No display/wayland in this environment (AGENTS.md §6), so the surface is
//! verified by its tests, not by a window.
#![allow(dead_code)]

use crate::app::session::{AuthPrerequisiteRefusal, AuthRowView, AuthSession};

/// The auth dialog view: the auth row plus the title text. Never silent — an
/// empty session titles "Не аутентифицирован", never an empty/fabricated name.
pub(crate) struct AuthDialogView {
    pub row: AuthRowView,
    pub title: String,
    pub authenticated: bool,
}

/// Build the auth dialog view from the existing session auth surface.
/// The demo login round-trip (`login_sso_for_demo` → `auth_row_view`) is what
/// demo-qualifies the auth row without a lab DC.
pub(crate) fn auth_dialog_view(auth: &AuthSession) -> AuthDialogView {
    let row = auth.auth_row_view();
    let title = row.row_text();
    let authenticated = row.authenticated;
    AuthDialogView {
        row,
        title,
        authenticated,
    }
}

/// Render the env-gated TLS prerequisite refusal so the prerequisite is always
/// named (AGENTS.md §7) — never a silent pass. Real Kerberos/TLS stays
/// `VETKA_LDAP_URL`-lab-gated partial.
pub(crate) fn tls_prerequisite_refusal_text(refusal: &AuthPrerequisiteRefusal) -> String {
    format!(
        "Предварительное условие TLS не выполнено ({}): {}",
        refusal.prerequisite, refusal.detail
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo_auth() -> AuthSession {
        let mut auth = AuthSession::new();
        auth.login_sso_for_demo();
        auth
    }

    fn tls_refusal() -> AuthPrerequisiteRefusal {
        AuthPrerequisiteRefusal::new(
            "VETKA_LDAP_URL",
            "TLS prerequisite VETKA_LDAP_URL is not configured; the real Kerberos/TLS auth path stays VETKA_LDAP_URL-lab-gated",
        )
    }

    #[test]
    fn auth_dialog_view_surfaces_the_auth_row() {
        let view = auth_dialog_view(&demo_auth());
        assert!(view.authenticated);
        assert_eq!(view.row.display_name, "Vetka demo (SSO)");
        assert_eq!(view.row.kind, "Sso");
        assert!(!view.title.is_empty());
        assert!(view.title.contains("Аутентифицирован"));
        assert_eq!(view.row.row_text(), view.title);
    }

    #[test]
    fn auth_dialog_view_titles_not_authenticated_when_empty() {
        let view = auth_dialog_view(&AuthSession::new());
        assert!(!view.authenticated);
        assert_eq!(view.title, "Не аутентифицирован");
        assert!(view.row.display_name.is_empty());
        assert_eq!(view.row.row_text(), view.title);
    }

    #[test]
    fn tls_prerequisite_refusal_names_the_prerequisite_and_is_never_silent() {
        let refusal = tls_refusal();
        assert_eq!(refusal.prerequisite, "VETKA_LDAP_URL");
        assert!(!refusal.detail.is_empty());
        assert!(refusal.detail.contains("VETKA_LDAP_URL"));
        let text = tls_prerequisite_refusal_text(&refusal);
        assert!(text.contains("VETKA_LDAP_URL"));
        assert!(!text.trim().is_empty());
        assert!(text.contains("TLS"));
    }

    #[test]
    fn auth_row_round_trip_is_demo_qualified() {
        let mut auth = AuthSession::new();
        assert!(!auth.auth_row_view().authenticated);
        auth.login_sso_for_demo();
        let row = auth.auth_row_view();
        assert!(row.authenticated);
        assert_eq!(row.display_name, "Vetka demo (SSO)");
        assert_eq!(row.row_text(), "Аутентифицирован: Vetka demo (SSO)");
        auth.logout();
        assert!(!auth.auth_row_view().authenticated);
        assert_eq!(auth.auth_row_view().row_text(), "Не аутентифицирован");
    }

    #[test]
    fn tls_prerequisite_refusal_is_never_an_ok_shape() {
        let refusal = tls_refusal();
        let text = tls_prerequisite_refusal_text(&refusal);
        assert!(!text.is_empty());
        assert!(text.starts_with("Предварительное условие TLS не выполнено"));
    }

    #[test]
    fn auth_dialog_view_kind_label_is_not_a_password() {
        let view = auth_dialog_view(&demo_auth());
        let lower = view.row.kind.to_lowercase();
        assert!(!lower.contains("password"));
        assert!(!view.title.to_lowercase().contains("password"));
    }

    #[test]
    fn auth_dialog_view_title_always_matches_the_row_text() {
        for auth in [AuthSession::new(), demo_auth()] {
            let view = auth_dialog_view(&auth);
            assert_eq!(view.title, view.row.row_text());
            assert_eq!(view.authenticated, view.row.authenticated);
        }
    }
}
