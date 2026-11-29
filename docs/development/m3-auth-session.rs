//! M3: auth session type — SSO/UPN/DOMAIN\user, no stored password, logout clears.
//! Pure logic, no infra change. Add to src/app/session.rs.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthKind {
    /// Windows single sign-on (current user, no credential material).
    Sso,
    /// Explicit UPN (user@realm) — password held only in memory for the bind call.
    Upn(String),
    /// Explicit DOMAIN\user — password held only in memory for the bind call.
    DomainUser { domain: String, user: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuthSession {
    pub kind: Option<AuthKind>,
    /// UPN/domain prefix shown in the title bar; never a password.
    pub display_name: String,
    /// True while a bind is in flight; a failed bind clears the material.
    pub binding: bool,
}

impl AuthSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_authenticated(&self) -> bool {
        self.kind.is_some() && !self.binding
    }

    pub fn login_sso(&mut self, display_name: String) {
        self.kind = Some(AuthKind::Sso);
        self.display_name = display_name;
        self.binding = false;
    }

    pub fn login_upn(&mut self, upn: String) {
        self.kind = Some(AuthKind::Upn(upn.clone()));
        self.display_name = upn;
        self.binding = false;
    }

    pub fn login_domain_user(&mut self, domain: String, user: String) {
        self.kind = Some(AuthKind::DomainUser { domain: domain.clone(), user: user.clone() });
        self.display_name = format!("{domain}\\{user}");
        self.binding = false;
    }

    /// Logout clears ALL state — no credential material survives.
    pub fn logout(&mut self) {
        self.kind = None;
        self.display_name.clear();
        self.binding = false;
    }

    /// Bind starts: mark in-flight so UI can show "connecting…" and a failed
    /// bind can be distinguished from an idle session.
    pub fn begin_bind(&mut self) {
        self.binding = true;
    }

    /// Bind finished (success or failure): clear the in-flight flag.
    pub fn end_bind(&mut self) {
        self.binding = false;
    }
}
