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
        session::Session,
    },
    infra::demo::compat::SessionDirectory,
};

pub(crate) struct DirectoryRuntime {
    directory: SessionDirectory,
    session: RefCell<Session<SessionDirectory>>,
    delivered_revision: Cell<u64>,
    refresh_legacy: RefCell<Option<Rc<dyn Fn()>>>,
}

impl DirectoryRuntime {
    pub(crate) fn new(id: SessionId) -> Self {
        let directory = SessionDirectory::new();
        let mut session = Session::new(id, directory.clone());
        session.dispatch(AppCommand::Window(WindowCommand::RegisterOrigin(WindowId(
            0,
        ))));
        session.enable_catalog();
        session.dispatch(AppCommand::Catalog(CatalogCommand::Refresh));
        Self {
            session: RefCell::new(session),
            directory,
            delivered_revision: Cell::new(0),
            refresh_legacy: RefCell::new(None),
        }
    }

    pub(crate) fn legacy_directory(&self) -> SessionDirectory {
        self.directory.clone()
    }

    pub(crate) fn install_legacy_refresh(&self, refresh: Rc<dyn Fn()>) {
        *self.refresh_legacy.borrow_mut() = Some(refresh);
    }

    pub(crate) fn retire(&self) {
        self.directory.retire();
        self.refresh_legacy.borrow_mut().take();
    }

    fn take_directory_change(&self) -> bool {
        self.directory.is_active()
            && self.delivered_revision.replace(self.directory.revision())
                != self.directory.revision()
    }

    pub(crate) fn publish_legacy_change(&self) -> bool {
        if !self.take_directory_change() {
            return false;
        }
        self.dispatch(AppCommand::Catalog(CatalogCommand::Refresh));
        true
    }

    pub(crate) fn dispatch(&self, command: AppCommand) -> AppUpdate {
        if !self.directory.is_active() {
            return AppUpdate::default();
        }
        let update = self.session.borrow_mut().dispatch(command);
        // A typed write already refreshes its catalog snapshot inside Session.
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

    fn description(runtime: &DirectoryRuntime) -> String {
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

    fn apply_description(runtime: &DirectoryRuntime, value: &str) -> AppUpdate {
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
    fn bridge_refreshes_both_paths_once() {
        let runtime = Rc::new(DirectoryRuntime::new(SessionId(1)));
        let legacy = Rc::new(RefCell::new(runtime.legacy_directory()));
        runtime.dispatch(AppCommand::Catalog(CatalogCommand::Browse("it".into())));
        let refreshes = Rc::new(RefCell::new(Vec::new()));
        runtime.install_legacy_refresh(Rc::new({
            let refreshes = refreshes.clone();
            let legacy = legacy.clone();
            let runtime = Rc::downgrade(&runtime);
            move || {
                let current = legacy.borrow().lookup(&"ivan".into()).unwrap().description;
                let runtime = runtime.upgrade().unwrap();
                assert_eq!(description(&runtime), current);
                refreshes.borrow_mut().push(current);
            }
        }));

        legacy
            .borrow_mut()
            .describe(&"ivan".into(), "Старая форма".into())
            .unwrap();
        assert!(runtime.publish_legacy_change());
        assert!(!runtime.publish_legacy_change());
        assert_eq!(description(&runtime), "Старая форма");
        assert_eq!(legacy.borrow().write_calls(), 1);
        assert!(refreshes.borrow().is_empty());

        let update = apply_description(&runtime, "Новая форма");
        assert_eq!(update.effects, [AppEffect::DirectoryChanged]);
        assert_eq!(description(&runtime), "Новая форма");
        assert_eq!(legacy.borrow().write_calls(), 2);
        assert_eq!(*refreshes.borrow(), ["Новая форма"]);
        assert!(!runtime.publish_legacy_change());

        assert!(
            legacy
                .borrow_mut()
                .describe(&"missing".into(), "Ошибка".into())
                .is_err()
        );
        assert_eq!(legacy.borrow().write_calls(), 3);
        assert!(!runtime.publish_legacy_change());
        assert_eq!(*refreshes.borrow(), ["Новая форма"]);
    }

    #[test]
    fn bridge_reset_rejects_stale_writes_and_refreshes() {
        let old = DirectoryRuntime::new(SessionId(1));
        let mut old_legacy = old.legacy_directory();
        old_legacy
            .describe(&"ivan".into(), "Перед выходом".into())
            .unwrap();
        old.retire();

        let current = DirectoryRuntime::new(SessionId(2));
        current.dispatch(AppCommand::Catalog(CatalogCommand::Browse("it".into())));
        let original = description(&current);
        let delivered = Rc::new(Cell::new(0));
        current.install_legacy_refresh(Rc::new({
            let delivered = delivered.clone();
            move || delivered.set(delivered.get() + 1)
        }));

        assert!(
            old_legacy
                .describe(&"ivan".into(), "Устаревшая форма".into())
                .is_err()
        );
        assert!(!old.publish_legacy_change());
        assert_eq!(
            apply_description(&old, "Устаревшая команда"),
            AppUpdate::default()
        );
        assert_eq!(old_legacy.write_calls(), 1);
        assert_eq!(description(&current), original);
        assert!(!current.publish_legacy_change());
        assert_eq!(delivered.get(), 0);
    }
}
