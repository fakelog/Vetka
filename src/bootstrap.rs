//! Composition of the demo directory ports and legacy controllers.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use crate::{
    app::{
        contracts::{
            AppCommand, AppEffect, AppUpdate, CatalogCommand, SessionId, WindowCommand, WindowId,
        },
        ports::DirectoryLifecycle,
        session::Session,
    },
    infra::demo::compat::SessionDirectory,
};

pub(crate) struct DirectoryRuntime<
    P: crate::app::ports::DirectoryReadPort
        + crate::app::ports::DirectoryWritePort
        + DirectoryLifecycle
        + Clone
        + 'static,
> {
    directory: P,
    session: RefCell<Session<P>>,
    delivered_revision: Cell<u64>,
    refresh_legacy: RefCell<Option<Rc<dyn Fn()>>>,
}

impl<
    P: crate::app::ports::DirectoryReadPort
        + crate::app::ports::DirectoryWritePort
        + DirectoryLifecycle
        + Clone
        + 'static,
> DirectoryRuntime<P>
{
    pub(crate) fn new(id: SessionId, directory: P) -> Self {
        let mut session = Session::new(id, directory.clone());
        let _ = session.auth();
        let _ = session.auth_mut();
        session.auth_mut().login_sso("Vetka demo (SSO)".to_string());
        let _ = session.auth_mut();
        session.dispatch(AppCommand::Window(WindowCommand::RegisterOrigin(WindowId(
            0,
        ))));
        session.enable_catalog();
        session.dispatch(AppCommand::Catalog(CatalogCommand::Refresh));
        let _ = session.catalog();
        #[cfg(feature = "ldap")]
        let _ = crate::ldap_session_factory();
        Self {
            directory,
            session: RefCell::new(session),
            delivered_revision: Cell::new(0),
            refresh_legacy: RefCell::new(None),
        }
    }

    pub(crate) fn legacy_directory(&self) -> std::cell::Ref<'_, P> {
        std::cell::Ref::map(self.session.borrow(), |s| &s.provider)
    }

    pub(crate) fn legacy_directory_mut(&self) -> std::cell::RefMut<'_, P> {
        std::cell::RefMut::map(self.session.borrow_mut(), |s| &mut s.provider)
    }

    pub(crate) fn install_legacy_refresh(&self, refresh: Rc<dyn Fn()>) {
        *self.refresh_legacy.borrow_mut() = Some(refresh);
    }

    pub(crate) fn retire(&self) {
        self.refresh_legacy.borrow_mut().take();
        self.delivered_revision.set(u64::MAX);
        self.session.borrow_mut().provider.retire();
    }

    pub(crate) fn publish_legacy_change(&self) -> bool {
        if !self.take_directory_change() {
            return false;
        }
        self.dispatch(AppCommand::Catalog(CatalogCommand::Refresh));
        true
    }

    fn take_directory_change(&self) -> bool {
        // Read provider state from the owned `directory` field (no RefCell borrow).
        if !self.directory.is_active() {
            return false;
        }
        let current = self.directory.revision();
        let previous = self.delivered_revision.replace(current);
        previous != current
    }

    pub(crate) fn dispatch(&self, command: AppCommand) -> AppUpdate {
        if !self.directory.is_active() {
            return AppUpdate::default();
        }
        let update = self.session.borrow_mut().dispatch(command);
        // A typed write already refreshes its catalog snapshot inside Session.
        // The RefMut above is dropped at the end of the statement, so take_directory_change
        // can read from the owned `directory` field without borrowing self.session.
        if update.effects.contains(&AppEffect::DirectoryChanged) && self.take_directory_change() {
            let refresh = self.refresh_legacy.borrow().clone();
            if let Some(refresh) = refresh {
                refresh();
            }
        }
        update
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        app::contracts::{EntryPatch, LoadState, ObjectId, PropertiesCommand, WindowId},
        directory_contracts::{DirectoryEditor, DirectoryReader},
    };

    fn description(runtime: &DirectoryRuntime<SessionDirectory>) -> String {
        let app = runtime.session.borrow();
        let LoadState::Ready(rows) = &app.catalog().rows else {
            panic!("expected catalog rows");
        };
        rows.iter()
            .find(|row| row.id == ObjectId::from("ivan"))
            .unwrap()
            .description
            .clone()
    }

    fn apply_description(runtime: &DirectoryRuntime<SessionDirectory>, value: &str) -> AppUpdate {
        let window = WindowId(1);
        runtime.dispatch(AppCommand::Properties(PropertiesCommand::Open {
            window,
            id: "ivan".into(),
        }));
        runtime.dispatch(AppCommand::Properties(PropertiesCommand::Apply {
            window,
            changes: EntryPatch {
                description: Some(value.into()),
                ..EntryPatch::default()
            },
        }))
    }

    #[test]
    fn bridge_refreshes_both_paths_once_fixed() {
        let directory = SessionDirectory::new();
        let runtime = Rc::new(DirectoryRuntime::new(SessionId(1), directory));
        runtime.dispatch(AppCommand::Catalog(CatalogCommand::Browse("it".into())));
        let refreshes = Rc::new(RefCell::new(Vec::new()));
        runtime.install_legacy_refresh(Rc::new({
            let refreshes = refreshes.clone();
            let runtime = Rc::downgrade(&runtime);
            move || {
                let current = runtime
                    .upgrade()
                    .unwrap()
                    .legacy_directory()
                    .lookup(&"ivan".into())
                    .unwrap()
                    .description;
                let runtime = runtime.upgrade().unwrap();
                assert_eq!(description(&runtime), current);
                refreshes.borrow_mut().push(current);
            }
        }));

        runtime
            .legacy_directory_mut()
            .describe(&"ivan".into(), "Старая форма".into())
            .unwrap();
        assert!(runtime.publish_legacy_change());
        assert!(!runtime.publish_legacy_change());
        assert_eq!(description(&runtime), "Старая форма");
        assert_eq!(runtime.legacy_directory().write_calls(), 1);
        assert!(refreshes.borrow().is_empty());

        let update = apply_description(&runtime, "Новая форма");
        assert_eq!(update.effects, [AppEffect::DirectoryChanged]);
        assert_eq!(description(&runtime), "Новая форма");
        assert_eq!(runtime.legacy_directory().write_calls(), 2);
        assert_eq!(*refreshes.borrow(), ["Новая форма"]);
        assert!(!runtime.publish_legacy_change());

        assert!(
            runtime
                .legacy_directory_mut()
                .describe(&"missing".into(), "Ошибка".into())
                .is_err()
        );
        assert_eq!(runtime.legacy_directory().write_calls(), 3);
        assert!(!runtime.publish_legacy_change());
        assert_eq!(*refreshes.borrow(), ["Новая форма"]);
    }

    #[test]
    fn bridge_reset_rejects_stale_writes_and_refreshes_fixed_v2() {
        let old_directory = SessionDirectory::new();
        let old = DirectoryRuntime::new(SessionId(1), old_directory);
        {
            let mut old_legacy = old.legacy_directory_mut();
            old_legacy
                .describe(&"ivan".into(), "Перед выходом".into())
                .unwrap();
        }
        old.retire();

        let current_directory = SessionDirectory::new();
        let current = DirectoryRuntime::new(SessionId(2), current_directory);
        current.dispatch(AppCommand::Catalog(CatalogCommand::Browse("it".into())));
        let original = description(&current);
        let delivered = Rc::new(Cell::new(0));
        current.install_legacy_refresh(Rc::new({
            let delivered = delivered.clone();
            move || delivered.set(delivered.get() + 1)
        }));

        let stale_result = {
            let mut old_legacy = old.legacy_directory_mut();
            old_legacy.describe(&"ivan".into(), "Устаревшая форма".into())
        };
        assert!(
            stale_result.is_err(),
            "expected retire to reject stale write, got {:?}",
            stale_result
        );
        assert!(!old.publish_legacy_change());
        assert_eq!(
            apply_description(&old, "Устаревшая команда"),
            AppUpdate::default()
        );
        assert_eq!(old.legacy_directory().write_calls(), 1);
        assert_eq!(description(&current), original);
        assert!(!current.publish_legacy_change());
        assert_eq!(delivered.get(), 0);
    }
}
