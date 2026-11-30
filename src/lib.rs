mod app;
mod bootstrap;
pub mod directory;
mod directory_contracts;
mod domain;
mod infra;
pub mod ui;

pub fn run() -> Result<(), slint::PlatformError> {
    ui::run_with(demo_session_factory())
}

fn demo_session_factory() -> impl Fn() -> ui::LegacySession<infra::demo::compat::SessionDirectory> {
    let next_session = std::cell::Cell::new(1);
    move || {
        let id = next_session.get();
        next_session.set(id + 1);
        let directory = infra::demo::compat::SessionDirectory::new();
        let runtime = std::rc::Rc::new(bootstrap::DirectoryRuntime::new(
            app::contracts::SessionId(id),
            directory.clone(),
        ));
        ui::LegacySession {
            provider: directory,
            dispatch: std::rc::Rc::new({
                let runtime = runtime.clone();
                move |command| runtime.dispatch(command)
            }),
            publish_change: std::rc::Rc::new({
                let runtime = runtime.clone();
                move || runtime.publish_legacy_change()
            }),
            install_refresh: Box::new({
                let runtime = runtime.clone();
                move |refresh| runtime.install_legacy_refresh(refresh)
            }),
            retire: Box::new({
                let runtime = runtime.clone();
                move || runtime.retire()
            }),
        }
    }
}

/// Second factory: a real LDAP/AD session behind the `ldap` feature and the
/// `VETKA_LDAP_URL`/`VETKA_LDAP_BIND` env gate.
///
/// Without the feature or without the env var this returns `None` (the caller
/// falls back to `demo_session_factory`). With the feature and the env var set
/// it builds `Session<LdapDirectory>` and wraps it in the same
/// `LegacySession<Rc<LdapDirectory>>` shape the UI already consumes, with the same
/// dispatch/publish/install_refresh/retire closures as the demo factory.
#[cfg(feature = "ldap")]
pub(crate) fn ldap_session_factory()
-> Option<impl Fn() -> ui::LegacySession<std::rc::Rc<crate::infra::ldap::LdapDirectory>>> {
    let url = std::env::var("VETKA_LDAP_URL").ok()?;
    let bind = std::env::var("VETKA_LDAP_BIND").unwrap_or_default();
    if url.trim().is_empty() {
        return None;
    }
    let tls = url.starts_with("ldaps://");
    let directory = std::rc::Rc::new(crate::directory::open_real(&url, &bind, tls).ok()?);
    let next_session = std::cell::Cell::new(1);
    Some(move || {
        let id = next_session.get();
        next_session.set(id + 1);
        let directory = directory.clone();
        let runtime = std::rc::Rc::new(bootstrap::DirectoryRuntime::new(
            app::contracts::SessionId(id),
            directory.clone(),
        ));
        // The real provider is carried inside the runtime's generic session;
        // the legacy_directory() bridge is demo-only and is NOT used here.
        // M2 keeps write ports Unsupported (writes are M3).
        ui::LegacySession {
            provider: directory.clone(),
            dispatch: std::rc::Rc::new({
                let runtime = runtime.clone();
                move |command| runtime.dispatch(command)
            }),
            publish_change: std::rc::Rc::new({
                let runtime = runtime.clone();
                move || runtime.publish_legacy_change()
            }),
            install_refresh: Box::new({
                let runtime = runtime.clone();
                move |refresh| runtime.install_legacy_refresh(refresh)
            }),
            retire: Box::new(move || runtime.retire()),
        }
    })
}
