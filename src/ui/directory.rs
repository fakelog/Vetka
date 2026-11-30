use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::Rc,
};

use super::{
    dialogs::{
        DelegationWizardController, DeleteConfirmDialogController, FindWindowController,
        FsmoDialogController, MoveDialogController, NewComputerDialogController,
        NewGroupDialogController, NewOuDialogController, NewUserWizardController,
        RaiseDflDialogController, RenameDialogController, ResetPasswordDialogController,
    },
    properties::{
        show_computer_properties, show_group_properties, show_multi_user_properties,
        show_ou_properties, show_resource_properties, show_user_properties,
    },
    slint_ui::{DirectoryUi, MainWindow},
    window_manager::{SharedWindowManager, WindowKey, WindowManager},
};
use crate::app::contracts::{
    AppCommand, AppEffect, AppError, CatalogCommand, DirectoryFeedback, KindFilter, ObjectAction,
    OperationsCommand, SelectionMode, SortKey, WindowCommand, WindowId, WindowTarget,
};
use crate::directory::{DirectoryEditor, DirectoryReader, Entry, ObjectId, ObjectKind};
use slint::{ComponentHandle, Weak};

struct Browser<P> {
    provider: Rc<RefCell<P>>,
    current: Entry,
    window: Weak<MainWindow>,
    advanced_features: bool,
    tree_visible: bool,
    selected_keys: HashSet<String>,
    last_selected_key: Option<String>,
    window_manager: SharedWindowManager,
    publish_change: Rc<dyn Fn() -> bool>,
    dispatch: super::dialogs::bulk_delete::Dispatch,
}

impl<P: DirectoryReader + DirectoryEditor + 'static> Browser<P> {
    fn new(
        provider: Rc<RefCell<P>>,
        window: Weak<MainWindow>,
        window_manager: SharedWindowManager,
        publish_change: Rc<dyn Fn() -> bool>,
        dispatch: super::dialogs::bulk_delete::Dispatch,
    ) -> Self {
        let current = provider.borrow().root();
        Self {
            provider,
            current,
            window,
            advanced_features: false,
            tree_visible: true,
            selected_keys: HashSet::new(),
            last_selected_key: None,
            window_manager,
            publish_change,
            dispatch,
        }
    }

    fn start(&mut self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let ui = window.global::<DirectoryUi>();
        ui.set_domain_name(self.current.name.as_str().into());
        ui.set_advanced_features(self.advanced_features);
        ui.set_tree_visible(self.tree_visible);
        self.refresh(false);
    }

    fn update_catalog(&mut self, command: CatalogCommand) {
        let Some(snapshot) = (self.dispatch)(AppCommand::Catalog(command)).catalog else {
            return;
        };
        self.selected_keys = snapshot
            .selected
            .iter()
            .map(|id| id.as_str().to_owned())
            .collect();
        self.last_selected_key = snapshot
            .selection_anchor
            .as_ref()
            .map(|id| id.as_str().to_owned());
        if let Some(container) = snapshot.container.as_ref() {
            let provider = self.provider.borrow();
            if let Some(entry) = provider.lookup(&container.0) {
                self.current = entry;
            } else if let Some(item) = snapshot.path.last() {
                // Saved queries are represented as a synthetic catalog container.
                let mut entry = provider.root();
                entry.parent = snapshot
                    .path
                    .iter()
                    .rev()
                    .nth(1)
                    .map(|parent| parent.id.clone());
                entry.id = item.id.clone();
                entry.name = item.name.clone();
                entry.kind = ObjectKind::Container;
                self.current = entry;
            }
        }
        if let Some(window) = self.window.upgrade() {
            super::bindings::catalog::publish(&window, &snapshot);
            // Successful actions continue to write their own status after this projection.
            window.global::<DirectoryUi>().set_status("".into());
        }
    }

    fn select(&mut self, key: &str) {
        self.select_multi(key, false, false);
    }

    fn select_multi(&mut self, key: &str, ctrl: bool, shift: bool) {
        let mode = if ctrl {
            SelectionMode::Toggle
        } else if shift {
            SelectionMode::Range
        } else {
            SelectionMode::Replace
        };
        self.update_catalog(if key.is_empty() {
            CatalogCommand::ClearSelection
        } else {
            CatalogCommand::Select {
                id: key.into(),
                mode,
            }
        });
    }

    fn toggle_advanced_features(&mut self) {
        self.advanced_features = !self.advanced_features;
        if let Some(window) = self.window.upgrade() {
            window
                .global::<DirectoryUi>()
                .set_advanced_features(self.advanced_features);
        }
        self.update_catalog(CatalogCommand::SetAdvanced(self.advanced_features));
    }

    fn toggle_tree(&mut self) {
        self.tree_visible = !self.tree_visible;
        if let Some(window) = self.window.upgrade() {
            window
                .global::<DirectoryUi>()
                .set_tree_visible(self.tree_visible);
        }
    }

    fn sort_by(&mut self, col: i32) {
        let sort = match col {
            0 => SortKey::Name,
            1 => SortKey::Kind,
            2 => SortKey::Description,
            _ => return,
        };
        self.update_catalog(CatalogCommand::Sort(sort));
    }

    fn set_kind_filter(&mut self, filter: &str) {
        let filter = match filter {
            "user" => KindFilter::User,
            "group" => KindFilter::Group,
            "computer" => KindFilter::Computer,
            "ou" => KindFilter::Ou,
            _ => KindFilter::All,
        };
        self.update_catalog(CatalogCommand::Filter(filter));
    }

    fn refresh(&mut self, notify_windows: bool) {
        self.update_catalog(CatalogCommand::Refresh);
        if let Some(window) = self.window.upgrade() {
            let info = self.provider.borrow().domain_info();
            window
                .global::<DirectoryUi>()
                .set_active_dc(info.active_dc.into());
        }
        if notify_windows {
            self.window_manager.borrow_mut().broadcast_refresh();
        }
    }

    fn refresh_after_write(&mut self) {
        if (self.publish_change)() {
            self.refresh(true);
        }
    }
}

fn submit_operation<P>(
    browser: &RefCell<Browser<P>>,
    make_command: impl FnOnce(&Browser<P>) -> Option<OperationsCommand>,
) {
    let (command, dispatch, window) = {
        let browser = browser.borrow();
        let Some(command) = make_command(&browser) else {
            return;
        };
        (command, browser.dispatch.clone(), browser.window.clone())
    };
    let update = dispatch(AppCommand::Operations(command));
    let Some(window) = window.upgrade() else {
        return;
    };
    for effect in update.effects {
        let status = match effect {
            AppEffect::DirectoryFeedback(DirectoryFeedback::SelectionStored {
                count,
                cut: true,
            }) => format!("Вырезано объектов: {count}"),
            AppEffect::DirectoryFeedback(DirectoryFeedback::SelectionStored {
                count,
                cut: false,
            }) => format!("Скопировано объектов: {count}"),
            AppEffect::DirectoryFeedback(DirectoryFeedback::ObjectsMoved { count }) => {
                format!("Перемещено объектов: {count}")
            }
            AppEffect::DirectoryFeedback(DirectoryFeedback::AccountChanged {
                name,
                enabled: true,
            }) => format!("Учётная запись '{name}' включена"),
            AppEffect::DirectoryFeedback(DirectoryFeedback::AccountChanged {
                name,
                enabled: false,
            }) => format!("Учётная запись '{name}' отключена"),
            AppEffect::DirectoryFeedback(DirectoryFeedback::DescriptionSaved) => {
                "Описание сохранено в демосеансе".into()
            }
            AppEffect::ShowError(AppError::NotFound { .. }) => "Объект не найден".into(),
            AppEffect::ShowError(_) => "Не удалось выполнить операцию".into(),
            _ => continue,
        };
        window.global::<DirectoryUi>().set_status(status.into());
    }
}

pub(crate) struct LegacySession<P> {
    pub(crate) provider: P,
    pub(crate) dispatch: super::dialogs::bulk_delete::Dispatch,
    pub(crate) publish_change: Rc<dyn Fn() -> bool>,
    pub(crate) install_refresh: Box<dyn FnOnce(Rc<dyn Fn()>)>,
    pub(crate) retire: Box<dyn FnOnce()>,
}

pub(super) fn init<P: DirectoryReader + DirectoryEditor + 'static>(
    window: &MainWindow,
    new_session: impl Fn() -> LegacySession<P> + 'static,
) {
    let retire = RefCell::new(Some(bind_session(window, new_session())));
    let ui = window.global::<DirectoryUi>();
    let window = window.as_weak();
    ui.on_end_session(move || {
        let Some(window) = window.upgrade() else {
            return;
        };
        let close_session = retire.borrow_mut().take();
        if let Some(close_session) = close_session {
            close_session();
            let close_session = bind_session(&window, new_session());
            *retire.borrow_mut() = Some(close_session);
        }
    });
}

fn bind_session<P: DirectoryReader + DirectoryEditor + 'static>(
    window: &MainWindow,
    session: LegacySession<P>,
) -> impl FnOnce() + use<P> {
    let window_manager = WindowManager::new_shared();
    let provider = Rc::new(RefCell::new(session.provider));
    let state = Rc::new(RefCell::new(Browser::new(
        provider.clone(),
        window.as_weak(),
        window_manager.clone(),
        session.publish_change,
        session.dispatch.clone(),
    )));
    state.borrow_mut().start();
    let ui = window.global::<DirectoryUi>();

    (session.install_refresh)(Rc::new({
        let browser = Rc::downgrade(&state);
        move || {
            if let Some(browser) = browser.upgrade() {
                browser.borrow_mut().refresh(true);
            }
        }
    }));

    let refresh_cb = Rc::new({
        let browser = Rc::downgrade(&state);
        move || {
            if let Some(browser) = browser.upgrade() {
                browser.borrow_mut().refresh_after_write();
            }
        }
    });

    let browser = state.clone();
    ui.on_search(move |query| {
        browser
            .borrow_mut()
            .update_catalog(CatalogCommand::Search(query.to_string()));
    });

    let browser = state.clone();
    ui.on_browse(move |key| {
        browser
            .borrow_mut()
            .update_catalog(CatalogCommand::Browse(key.as_str().into()));
    });

    let browser = state.clone();
    ui.on_back(move || browser.borrow_mut().update_catalog(CatalogCommand::Back));

    let browser = state.clone();
    ui.on_forward(move || browser.borrow_mut().update_catalog(CatalogCommand::Forward));

    let browser = state.clone();
    ui.on_toggle_branch(move |key| {
        browser
            .borrow_mut()
            .update_catalog(CatalogCommand::ToggleBranch(key.as_str().into()));
    });

    let browser = state.clone();
    ui.on_up(move || {
        let parent = browser.borrow().current.parent.clone();
        if let Some(parent) = parent {
            browser
                .borrow_mut()
                .update_catalog(CatalogCommand::Browse(parent));
        }
    });

    let browser = state.clone();
    ui.on_select_row(move |key| browser.borrow_mut().select(key.as_str()));

    let browser = state.clone();
    ui.on_select_multi(move |key, ctrl, shift| {
        browser.borrow_mut().select_multi(key.as_str(), ctrl, shift)
    });

    let browser = state.clone();
    ui.on_save_description(move |description| {
        submit_operation(&browser, |browser| {
            let window = browser.window.upgrade()?;
            let key = window.global::<DirectoryUi>().get_selected().key;
            (!key.is_empty()).then(|| OperationsCommand::SaveDescription {
                id: key.as_str().into(),
                value: description.to_string(),
            })
        });
    });

    // View toggles
    let browser = state.clone();
    ui.on_toggle_advanced_features(move || browser.borrow_mut().toggle_advanced_features());

    let browser = state.clone();
    ui.on_toggle_tree(move || browser.borrow_mut().toggle_tree());

    let browser = state.clone();
    ui.on_refresh(move || {
        let mut browser = browser.borrow_mut();
        (browser.publish_change)();
        browser.refresh(true);
    });

    let browser = state.clone();
    ui.on_sort_by(move |col| browser.borrow_mut().sort_by(col));

    let browser = state.clone();
    ui.on_set_kind_filter(move |filter| browser.borrow_mut().set_kind_filter(filter.as_str()));

    // Clipboard & Delete
    let browser = state.clone();
    ui.on_cut_selected(move || {
        submit_operation(&browser, |browser| {
            Some(OperationsCommand::StoreSelection {
                ids: browser
                    .selected_keys
                    .iter()
                    .map(|id| ObjectId::from(id.as_str()))
                    .collect(),
                cut: true,
            })
        });
    });

    let browser = state.clone();
    ui.on_copy_selected(move || {
        submit_operation(&browser, |browser| {
            Some(OperationsCommand::StoreSelection {
                ids: browser
                    .selected_keys
                    .iter()
                    .map(|id| ObjectId::from(id.as_str()))
                    .collect(),
                cut: false,
            })
        });
    });

    let browser = state.clone();
    ui.on_paste_selected(move || {
        submit_operation(&browser, |browser| {
            Some(OperationsCommand::PasteSelection {
                target: browser.current.id.clone(),
            })
        });
    });

    let browser = state.clone();
    let dispatch = session.dispatch;
    ui.on_delete_selected(move || {
        let (mut ids, window, manager) = {
            let browser = browser.borrow();
            (
                browser
                    .selected_keys
                    .iter()
                    .map(|key| ObjectId::from(key.as_str()))
                    .collect::<Vec<_>>(),
                browser.window.clone(),
                browser.window_manager.clone(),
            )
        };
        if ids.len() == 1 {
            if let Some(window) = window.upgrade() {
                window
                    .global::<DirectoryUi>()
                    .invoke_open_delete(ids[0].as_str().into());
            }
            return;
        }
        if ids.is_empty() || manager.borrow().focus_or_show(&WindowKey::BulkDelete) {
            return;
        }
        ids.sort_unstable_by(|a, b| a.as_str().cmp(b.as_str()));
        let result = super::dialogs::bulk_delete::show(dispatch.clone(), ids, {
            let window = window.clone();
            move |status| {
                if let Some(window) = window.upgrade() {
                    window.global::<DirectoryUi>().set_status(status.into());
                }
            }
        });
        match result {
            Ok(Some(dialog)) => manager
                .borrow_mut()
                .register(WindowKey::BulkDelete, dialog, None),
            Ok(None) => {}
            Err(_) => {
                if let Some(window) = window.upgrade() {
                    window
                        .global::<DirectoryUi>()
                        .set_status("Не удалось открыть подтверждение удаления".into());
                }
            }
        }
    });

    let browser = state.clone();
    ui.on_toggle_enabled(move |key| {
        submit_operation(&browser, |_| {
            Some(OperationsCommand::ToggleAccount {
                id: key.as_str().into(),
            })
        });
    });

    // Window Manager Actions
    let browser = state.clone();
    let wm = window_manager.clone();
    let prov = provider.clone();
    let refresh = refresh_cb.clone();
    ui.on_open_properties(move |key| {
        let b = browser.borrow();
        // Check if multiple items are selected in the workspace
        if b.selected_keys.len() > 1 {
            let entries: Vec<Entry> = b
                .selected_keys
                .iter()
                .filter_map(|k| b.provider.borrow().lookup(&ObjectId::from(k.as_str())))
                .collect();
            if entries.len() > 1 {
                let win_key = WindowKey::Properties(format!("multi_{}", entries.len()));
                let mut mgr = wm.borrow_mut();
                if !mgr.focus_or_show(&win_key) {
                    let r = refresh.clone();
                    let win = show_multi_user_properties(&entries, prov.clone(), move || r());
                    mgr.register(win_key, win, None);
                }
                return;
            }
        }

        let target_id = if key.is_empty() {
            b.last_selected_key
                .as_ref()
                .map(|k| ObjectId::from(k.as_str()))
                .unwrap_or_else(|| b.current.id.clone())
        } else {
            ObjectId::from(key.as_str())
        };

        if let Some(entry) = b.provider.borrow().lookup(&target_id) {
            let win_key = WindowKey::Properties(target_id.as_str().to_string());
            let mut mgr = wm.borrow_mut();
            if !mgr.focus_or_show(&win_key) {
                let r = refresh.clone();
                match entry.kind {
                    ObjectKind::User | ObjectKind::Contact => {
                        let win = show_user_properties(&entry, prov.clone(), move || r());
                        mgr.register(win_key, win, None);
                    }
                    ObjectKind::Group => {
                        let win = show_group_properties(&entry, prov.clone(), move || r());
                        mgr.register(win_key, win, None);
                    }
                    ObjectKind::Computer => {
                        let win = show_computer_properties(&entry, prov.clone(), move || r());
                        mgr.register(win_key, win, None);
                    }
                    ObjectKind::Unit | ObjectKind::Container | ObjectKind::Domain => {
                        let win = show_ou_properties(&entry, prov.clone(), move || r());
                        mgr.register(win_key, win, None);
                    }
                    ObjectKind::SharedFolder | ObjectKind::Printer => {
                        let win = show_resource_properties(&entry, prov.clone(), move || r());
                        mgr.register(win_key, win, None);
                    }
                }
            }
        }
    });

    let browser = state.clone();
    let wm = window_manager.clone();
    let prov = provider.clone();
    let refresh = refresh_cb.clone();
    ui.on_open_new_wizard(move |kind| {
        let b = browser.borrow();
        let target_container_id = b.current.id.clone();
        let target_container_name = b.current.name.clone();
        let win_key = WindowKey::NewWizard(format!("{}_{}", kind, target_container_id.as_str()));
        let mut mgr = wm.borrow_mut();
        if !mgr.focus_or_show(&win_key) {
            let r = refresh.clone();
            match kind.as_str() {
                "user" => {
                    if let Ok(win) = NewUserWizardController::show(
                        target_container_id,
                        &target_container_name,
                        prov.clone(),
                        move |_id| r(),
                    ) {
                        mgr.register(win_key, win, None);
                    }
                }
                "group" => {
                    if let Ok(win) = NewGroupDialogController::show(
                        target_container_id,
                        &target_container_name,
                        prov.clone(),
                        move |_id| r(),
                    ) {
                        mgr.register(win_key, win, None);
                    }
                }
                "ou" => {
                    if let Ok(win) = NewOuDialogController::show(
                        target_container_id,
                        &target_container_name,
                        prov.clone(),
                        move |_id| r(),
                    ) {
                        mgr.register(win_key, win, None);
                    }
                }
                "computer" => {
                    if let Ok(win) = NewComputerDialogController::show(
                        target_container_id,
                        &target_container_name,
                        prov.clone(),
                        move |_id| r(),
                    ) {
                        mgr.register(win_key, win, None);
                    }
                }
                _ => {}
            }
        }
    });

    let wm = window_manager.clone();
    let prov = provider.clone();
    let refresh = refresh_cb.clone();
    let active_browser = Rc::downgrade(&state);
    let find_origin = Cell::new(1);
    ui.on_open_find(move || {
        let win_key = WindowKey::Find;
        let mut mgr = wm.borrow_mut();
        if !mgr.focus_or_show(&win_key) {
            let open_props = {
                let wm = wm.clone();
                let prov = prov.clone();
                let r = refresh.clone();
                let browser = active_browser.clone();
                move |id: ObjectId| {
                    if browser.upgrade().is_none() {
                        return;
                    }
                    if let Some(entry) = prov.borrow().lookup(&id) {
                        let prop_key = WindowKey::Properties(id.as_str().to_string());
                        let mut mgr = wm.borrow_mut();
                        if !mgr.focus_or_show(&prop_key) {
                            let r_cb = r.clone();
                            match entry.kind {
                                ObjectKind::User | ObjectKind::Contact => {
                                    let win =
                                        show_user_properties(&entry, prov.clone(), move || r_cb());
                                    mgr.register(prop_key, win, None);
                                }
                                ObjectKind::Group => {
                                    let win =
                                        show_group_properties(&entry, prov.clone(), move || r_cb());
                                    mgr.register(prop_key, win, None);
                                }
                                ObjectKind::Computer => {
                                    let win =
                                        show_computer_properties(&entry, prov.clone(), move || {
                                            r_cb()
                                        });
                                    mgr.register(prop_key, win, None);
                                }
                                ObjectKind::Unit | ObjectKind::Container | ObjectKind::Domain => {
                                    let win =
                                        show_ou_properties(&entry, prov.clone(), move || r_cb());
                                    mgr.register(prop_key, win, None);
                                }
                                ObjectKind::SharedFolder | ObjectKind::Printer => {
                                    let win =
                                        show_resource_properties(&entry, prov.clone(), move || {
                                            r_cb()
                                        });
                                    mgr.register(prop_key, win, None);
                                }
                            }
                        }
                    }
                }
            };
            let on_move = {
                let wm = wm.clone();
                let prov = prov.clone();
                let r = refresh.clone();
                let browser = active_browser.clone();
                move |id: ObjectId| {
                    if browser.upgrade().is_none() {
                        return;
                    }
                    let move_key = WindowKey::Move(id.as_str().to_string());
                    let mut mgr = wm.borrow_mut();
                    if !mgr.focus_or_show(&move_key) {
                        let r_cb = r.clone();
                        if let Ok(win) =
                            MoveDialogController::show(id, prov.clone(), move || r_cb())
                        {
                            mgr.register(move_key, win, None);
                        }
                    }
                }
            };
            let on_delete = {
                let wm = wm.clone();
                let prov = prov.clone();
                let r = refresh.clone();
                let browser = active_browser.clone();
                move |id: ObjectId| {
                    if browser.upgrade().is_none() {
                        return;
                    }
                    let del_key = WindowKey::Delete(id.as_str().to_string());
                    let mut mgr = wm.borrow_mut();
                    if !mgr.focus_or_show(&del_key) {
                        let r_cb = r.clone();
                        if let Ok(win) =
                            DeleteConfirmDialogController::show(id, prov.clone(), move || r_cb())
                        {
                            mgr.register(del_key, win, None);
                        }
                    }
                }
            };
            let origin = WindowId(find_origin.get());
            find_origin.set(origin.0 + 1);
            let dispatch = match active_browser.upgrade() {
                Some(browser) => browser.borrow().dispatch.clone(),
                None => return,
            };
            if let Ok(win) = FindWindowController::show_for_origin(prov.clone(), origin, {
                let dispatch = dispatch.clone();
                move |request| {
                    let update = dispatch(AppCommand::Window(WindowCommand::Request(request)));
                    for effect in update.effects {
                        if let AppEffect::OpenWindow(route) = effect {
                            match route.request.target {
                                WindowTarget::Properties { id } => open_props(id),
                                WindowTarget::ObjectAction {
                                    id,
                                    action: ObjectAction::Move,
                                } => on_move(id),
                                WindowTarget::ObjectAction {
                                    id,
                                    action: ObjectAction::Delete,
                                } => on_delete(id),
                                _ => {}
                            }
                        }
                    }
                }
            }) {
                dispatch(AppCommand::Window(WindowCommand::RegisterOrigin(origin)));
                win.on_close_window({
                    let weak = win.as_weak();
                    let dispatch = dispatch.clone();
                    move || {
                        dispatch(AppCommand::Window(WindowCommand::CloseOrigin(origin)));
                        if let Some(win) = weak.upgrade() {
                            let _ = win.hide();
                        }
                    }
                });
                win.window().on_close_requested(move || {
                    dispatch(AppCommand::Window(WindowCommand::CloseOrigin(origin)));
                    slint::CloseRequestResponse::HideWindow
                });
                mgr.register(win_key, win, None);
            }
        }
    });

    let wm = window_manager.clone();
    let prov = provider.clone();
    let refresh = refresh_cb.clone();
    ui.on_open_fsmo(move || {
        let win_key = WindowKey::Fsmo;
        let mut mgr = wm.borrow_mut();
        if !mgr.focus_or_show(&win_key) {
            let r = refresh.clone();
            if let Ok(win) = FsmoDialogController::show(prov.clone(), move || r()) {
                let dialog = win.as_weak();
                let provider = prov.clone();
                mgr.register(
                    win_key,
                    win,
                    Some(Box::new(move || {
                        if let Some(dialog) = dialog.upgrade() {
                            dialog.set_active_dc(provider.borrow().domain_info().active_dc.into());
                        }
                    })),
                );
            }
        }
    });

    let browser = state.clone();
    let wm = window_manager.clone();
    let prov = provider.clone();
    let refresh = refresh_cb.clone();
    ui.on_open_delegation(move |target| {
        let b = browser.borrow();
        let target_id = if target.is_empty() {
            b.current.id.clone()
        } else {
            ObjectId::from(target.as_str())
        };
        let target_name = b.current.name.clone();
        let win_key = WindowKey::Delegation(target_id.as_str().to_string());
        let mut mgr = wm.borrow_mut();
        if !mgr.focus_or_show(&win_key) {
            let r = refresh.clone();
            if let Ok(win) =
                DelegationWizardController::show(target_id, &target_name, prov.clone(), move || r())
            {
                mgr.register_with_hide(win_key, win, |wizard| wizard.invoke_cancel());
            }
        }
    });

    let wm = window_manager.clone();
    let prov = provider.clone();
    let refresh = refresh_cb.clone();
    ui.on_open_raise_dfl(move || {
        let win_key = WindowKey::RaiseDfl;
        let mut mgr = wm.borrow_mut();
        if !mgr.focus_or_show(&win_key) {
            let r = refresh.clone();
            if let Ok(win) = RaiseDflDialogController::show(prov.clone(), move || r()) {
                mgr.register(win_key, win, None);
            }
        }
    });

    let browser = state.clone();
    let wm = window_manager.clone();
    let prov = provider.clone();
    let refresh = refresh_cb.clone();
    ui.on_open_reset_password(move |target| {
        let target_id = if target.is_empty() {
            let b = browser.borrow();
            ObjectId::from(
                b.last_selected_key
                    .as_deref()
                    .unwrap_or(b.current.id.as_str()),
            )
        } else {
            ObjectId::from(target.as_str())
        };
        let win_key = WindowKey::ResetPassword(target_id.as_str().to_string());
        let mut mgr = wm.borrow_mut();
        if !mgr.focus_or_show(&win_key) {
            let r = refresh.clone();
            if let Ok(win) =
                ResetPasswordDialogController::show(target_id, prov.clone(), move || r())
            {
                mgr.register(win_key, win, None);
            }
        }
    });

    let browser = state.clone();
    let wm = window_manager.clone();
    let prov = provider.clone();
    let refresh = refresh_cb.clone();
    ui.on_open_move(move |target| {
        let target_id = if target.is_empty() {
            let b = browser.borrow();
            ObjectId::from(
                b.last_selected_key
                    .as_deref()
                    .unwrap_or(b.current.id.as_str()),
            )
        } else {
            ObjectId::from(target.as_str())
        };
        let win_key = WindowKey::Move(target_id.as_str().to_string());
        let mut mgr = wm.borrow_mut();
        if !mgr.focus_or_show(&win_key) {
            let r = refresh.clone();
            if let Ok(win) = MoveDialogController::show(target_id, prov.clone(), move || r()) {
                mgr.register(win_key, win, None);
            }
        }
    });

    let browser = state.clone();
    let wm = window_manager.clone();
    let prov = provider.clone();
    let refresh = refresh_cb.clone();
    ui.on_open_rename(move |target| {
        let target_id = if target.is_empty() {
            let b = browser.borrow();
            ObjectId::from(
                b.last_selected_key
                    .as_deref()
                    .unwrap_or(b.current.id.as_str()),
            )
        } else {
            ObjectId::from(target.as_str())
        };
        let win_key = WindowKey::Rename(target_id.as_str().to_string());
        let mut mgr = wm.borrow_mut();
        if !mgr.focus_or_show(&win_key) {
            let r = refresh.clone();
            if let Ok(win) = RenameDialogController::show(target_id, prov.clone(), move || r()) {
                mgr.register(win_key, win, None);
            }
        }
    });

    let browser = state.clone();
    let wm = window_manager.clone();
    let prov = provider.clone();
    let refresh = refresh_cb.clone();
    ui.on_open_delete(move |key| {
        let target_id = if key.is_empty() {
            let b = browser.borrow();
            ObjectId::from(
                b.last_selected_key
                    .as_deref()
                    .unwrap_or(b.current.id.as_str()),
            )
        } else {
            ObjectId::from(key.as_str())
        };
        let win_key = WindowKey::Delete(target_id.as_str().to_string());
        let mut mgr = wm.borrow_mut();
        if !mgr.focus_or_show(&win_key) {
            let r = refresh.clone();
            if let Ok(win) =
                DeleteConfirmDialogController::show(target_id, prov.clone(), move || r())
            {
                mgr.register(win_key, win, None);
            }
        }
    });

    let wm = window_manager.clone();
    let prov = provider.clone();
    ui.on_open_connect_domain(move || {
        let mut manager = wm.borrow_mut();
        if !manager.focus_or_show(&WindowKey::ConnectDomain)
            && let Ok(dialog) =
                super::dialogs::actions::domain_connection(prov.clone(), false, || {})
        {
            manager.register(WindowKey::ConnectDomain, dialog, None);
        }
    });

    let wm = window_manager.clone();
    let prov = provider.clone();
    ui.on_open_connect_dc(move || {
        let mut manager = wm.borrow_mut();
        let refresh = refresh_cb.clone();
        if !manager.focus_or_show(&WindowKey::ConnectDc)
            && let Ok(dialog) =
                super::dialogs::actions::domain_connection(prov.clone(), true, move || refresh())
        {
            manager.register(WindowKey::ConnectDc, dialog, None);
        }
    });

    let wm = window_manager.clone();
    ui.on_open_about(move || {
        let mut manager = wm.borrow_mut();
        if !manager.focus_or_show(&WindowKey::About)
            && let Ok(dialog) = super::dialogs::AboutDialog::new()
        {
            dialog.set_version(env!("CARGO_PKG_VERSION").into());
            let weak = dialog.as_weak();
            dialog.on_close_dialog(move || {
                if let Some(dialog) = weak.upgrade() {
                    let _ = dialog.hide();
                }
            });
            manager.register(WindowKey::About, dialog, None);
        }
    });

    let browser = state.clone();
    ui.on_add_to_group(move |key| {
        if let Some(window) = browser.borrow().window.upgrade() {
            window
                .global::<DirectoryUi>()
                .set_status(format!("Добавление '{}' в группу", key).into());
        }
    });

    move || {
        (session.retire)();
        window_manager.borrow_mut().close_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::slint_ui::DirectoryKind;
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use slint::platform::{Platform, PointerEventButton, WindowAdapter, WindowEvent};
    use slint::{LogicalPosition, Model, PhysicalSize, PlatformError};

    #[derive(Default)]
    struct Headless {
        windows: Rc<RefCell<Vec<std::rc::Weak<MinimalSoftwareWindow>>>>,
    }

    impl Platform for Headless {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
            let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
            self.windows.borrow_mut().push(Rc::downgrade(&window));
            Ok(window)
        }
    }

    fn show_catalog(platform: Headless, width: u32, height: u32) -> MainWindow {
        slint::platform::set_platform(Box::new(platform)).unwrap();
        let window = MainWindow::new().unwrap();
        super::super::navigation::NavigationController::new().init(&window);
        init(&window, crate::demo_session_factory());
        window
            .global::<super::super::slint_ui::NavigationController>()
            .set_current_page(super::super::slint_ui::NavigationItem {
                id: 2,
                name: "Home".into(),
            });
        window.window().set_size(PhysicalSize::new(width, height));
        window.show().unwrap();
        window
    }

    fn click(window: &slint::Window, x: f32, y: f32, button: PointerEventButton) {
        let position = LogicalPosition::new(x, y);
        window.dispatch_event(WindowEvent::PointerMoved { position });
        window.dispatch_event(WindowEvent::PointerPressed { position, button });
        window.dispatch_event(WindowEvent::PointerReleased { position, button });
    }

    #[test]
    fn toolbar_navigates_catalog_history() {
        let window = show_catalog(Headless::default(), 1240, 780);
        let ui = window.global::<DirectoryUi>();
        let click_toolbar = |x| click(window.window(), x, 28.0, PointerEventButton::Left);
        let sidebar_width = 241.0;

        assert!(!ui.get_can_go_back());
        assert!(!ui.get_can_go_forward());
        click_toolbar(sidebar_width + 27.0);
        assert!(!ui.get_tree_visible());
        click_toolbar(27.0);
        assert!(ui.get_tree_visible());

        ui.invoke_browse("people".into());
        ui.invoke_browse("it".into());
        ui.invoke_search("Иван".into());
        ui.invoke_select_row("ivan".into());
        assert_eq!(ui.get_selected_count(), 1);

        click_toolbar(sidebar_width + 75.0);
        assert_eq!(ui.get_current_key(), "people");
        assert_eq!(ui.get_query(), "");
        assert_eq!(ui.get_selected_count(), 0);
        assert!(ui.get_can_go_forward());

        ui.invoke_browse("missing".into());
        ui.invoke_browse("people".into());
        ui.invoke_forward();
        assert_eq!(ui.get_current_key(), "it");
        assert!(!ui.get_can_go_forward());

        ui.invoke_back();
        ui.invoke_up();
        assert_eq!(ui.get_current_key(), "root");
        assert!(!ui.get_can_go_forward());
        ui.invoke_back();
        assert_eq!(ui.get_current_key(), "people");
        ui.invoke_back();
        assert_eq!(ui.get_current_key(), "root");
        assert!(!ui.get_can_go_back());

        ui.invoke_end_session();
        assert!(!ui.get_can_go_back());
        assert!(!ui.get_can_go_forward());
        window.hide().unwrap();
    }

    #[test]
    fn compact_catalog_menu_can_end_the_session() {
        let window = show_catalog(Headless::default(), 700, 490);
        let ui = window.global::<DirectoryUi>();
        click(window.window(), 27.0, 28.0, PointerEventButton::Left);
        click(window.window(), 100.0, 274.0, PointerEventButton::Left);
        assert_eq!(ui.get_current_key(), "computers_container");
        ui.invoke_up();

        ui.invoke_browse("it".into());
        ui.invoke_back();
        assert!(ui.get_can_go_forward());

        click(window.window(), 534.0, 212.0, PointerEventButton::Left);
        click(window.window(), 438.0, 396.0, PointerEventButton::Left);

        assert_eq!(
            window
                .global::<super::super::slint_ui::NavigationController>()
                .get_current_page()
                .id,
            1
        );
        assert!(!ui.get_can_go_forward());
        window.hide().unwrap();
    }

    #[test]
    fn domain_sidebar_context_menu_opens_connection_dialogs() {
        let platform = Headless::default();
        let windows = platform.windows.clone();
        let window = show_catalog(platform, 1240, 780);
        let ui = window.global::<DirectoryUi>();
        assert_eq!(ui.get_active_dc(), "DC1.vetka.example");
        ui.invoke_browse("it".into());

        // The controller command must work without navigating away from the current OU.
        click(window.window(), 92.0, 105.0, PointerEventButton::Right);
        click(window.window(), 55.0, 152.0, PointerEventButton::Left);
        assert_eq!(ui.get_current_key(), "it");
        let controller_dialog = windows.borrow().last().unwrap().upgrade().unwrap();
        assert_eq!(windows.borrow().len(), 2);
        assert!(controller_dialog.window().is_visible());
        let controller = controller_dialog.window();
        controller.set_size(PhysicalSize::new(440, 260));
        click(controller, 100.0, 174.0, PointerEventButton::Left);
        click(controller, 360.0, 225.0, PointerEventButton::Left);
        assert_eq!(ui.get_active_dc(), "DC2.vetka.example");
        assert_eq!(ui.get_current_key(), "it");
        assert!(!controller.is_visible());

        click(window.window(), 215.0, 105.0, PointerEventButton::Left);
        click(window.window(), 55.0, 188.0, PointerEventButton::Left);
        assert_eq!(windows.borrow().len(), 3);
        let domain_dialog = windows.borrow().last().unwrap().upgrade().unwrap();
        assert!(domain_dialog.window().is_visible());
        ui.invoke_end_session();
        assert!(!domain_dialog.window().is_visible());
        assert_eq!(ui.get_active_dc(), "DC1.vetka.example");
        window.hide().unwrap();
    }

    #[test]
    fn catalog_properties_open_separate_windows() {
        let platform = Headless::default();
        let windows = platform.windows.clone();
        slint::platform::set_platform(Box::new(platform)).unwrap();
        let window = MainWindow::new().unwrap();
        init(&window, crate::demo_session_factory());
        window.show().unwrap();
        let ui = window.global::<DirectoryUi>();
        let visible_windows = || {
            windows
                .borrow()
                .iter()
                .filter_map(std::rc::Weak::upgrade)
                .filter(|window| window.window().is_visible())
                .count()
        };

        assert_eq!(visible_windows(), 1);
        ui.invoke_open_properties("ivan".into());
        assert_eq!(visible_windows(), 2);
        ui.invoke_open_properties("ivan".into());
        assert_eq!(visible_windows(), 2);
        ui.invoke_open_properties("it".into());
        assert_eq!(visible_windows(), 3);

        ui.invoke_end_session();
        assert_eq!(visible_windows(), 1);
        ui.invoke_open_properties("ivan".into());
        assert_eq!(visible_windows(), 2);
        ui.invoke_end_session();
        window.hide().unwrap();
    }

    #[test]
    fn search_edit_reopen_and_reset_demo() {
        slint::platform::set_platform(Box::new(Headless::default())).unwrap();
        let window = MainWindow::new().unwrap();
        init(&window, crate::demo_session_factory());
        let ui = window.global::<DirectoryUi>();
        assert_eq!(ui.get_current_key(), "root");
        assert_eq!(ui.get_domain_name(), "vetka.example");

        // Advanced features off: System and LostAndFound are hidden
        assert!(!ui.get_advanced_features());
        assert_eq!(ui.get_rows().row_count(), 10);
        assert_eq!(ui.get_tree().row_count(), 12);
        assert_eq!(
            (
                ui.get_total_users(),
                ui.get_total_groups(),
                ui.get_total_computers()
            ),
            (4, 3, 4)
        );
        assert!(ui.get_tree().row_data(0).unwrap().expanded);
        assert!(!ui.get_tree().row_data(1).unwrap().expanded);

        // Toggle advanced features on: System and LostAndFound become visible
        ui.invoke_toggle_advanced_features();
        assert!(ui.get_advanced_features());
        assert_eq!(ui.get_rows().row_count(), 12);
        assert_eq!(ui.get_tree().row_count(), 14);

        // Toggle advanced features back off
        ui.invoke_toggle_advanced_features();
        assert!(!ui.get_advanced_features());
        assert_eq!(ui.get_rows().row_count(), 10);

        ui.invoke_select_row("dc_container".into());
        assert_eq!(ui.get_selected_count(), 1);
        ui.invoke_delete_selected();
        assert_eq!(ui.get_selected_count(), 1);
        assert!(ui.get_rows().iter().any(|row| row.key == "dc_container"));

        // Expand "people" branch in tree
        ui.invoke_toggle_branch("people".into());
        assert!(ui.get_tree().iter().any(|r| r.key == "it" && r.depth == 2));
        assert_eq!(ui.get_current_key(), "root");
        ui.invoke_toggle_branch("people".into());

        // Search
        ui.invoke_search("Кадров".into());
        let hr = ui.get_rows().iter().find(|r| r.key == "hr").unwrap();
        ui.invoke_browse(hr.key);
        assert_eq!(ui.get_query(), "");
        assert_eq!(ui.get_current_name(), "Отдел кадров");

        ui.invoke_browse("people".into());
        ui.invoke_up();
        assert_eq!(ui.get_current_name(), "vetka.example");

        // Search and multi-selection
        ui.invoke_search("Иван Орлов".into());
        assert_eq!(ui.get_rows().row_count(), 1);
        let user = ui.get_rows().row_data(0).unwrap();
        ui.invoke_select_row(user.key.clone());
        ui.invoke_save_description("Дежурный".into());
        ui.invoke_search("".into());
        ui.invoke_browse("it".into());
        ui.invoke_select_row(user.key.clone());
        assert_eq!(ui.get_draft(), "Дежурный");

        // Test multi-selection
        ui.invoke_select_multi(user.key.clone(), true, false);
        assert_eq!(ui.get_selected_count(), 0);
        ui.invoke_select_multi(user.key.clone(), false, false);
        assert_eq!(ui.get_selected_count(), 1);

        ui.invoke_select_row("".into());
        assert!(ui.get_draft().is_empty());
        assert!(ui.get_selected().key.is_empty());

        ui.invoke_search("нет совпадений".into());
        assert_eq!(ui.get_rows().row_count(), 0);

        // Test kind filter
        ui.invoke_browse("it".into());
        ui.invoke_set_kind_filter("user".into());
        assert_eq!(ui.get_kind_filter(), "user");
        for i in 0..ui.get_rows().row_count() {
            let r = ui.get_rows().row_data(i).unwrap();
            assert_eq!(r.object_kind, DirectoryKind::User);
        }
        ui.invoke_set_kind_filter("all".into());

        // Test sorting
        ui.invoke_sort_by(0);
        assert_eq!(ui.get_sort_column(), 0);
        assert_eq!(ui.get_sort_ascending(), false);
        ui.invoke_sort_by(0);
        assert_eq!(ui.get_sort_ascending(), true);

        ui.invoke_end_session();
        assert_eq!(ui.get_current_key(), "root");
        assert_eq!(ui.get_query(), "");
        assert!(!ui.get_can_go_up());
        assert!(ui.get_selected().key.is_empty());

        ui.invoke_browse("it".into());
        ui.invoke_select_row(user.key);
        assert_eq!(ui.get_draft(), user.description);
        ui.invoke_end_session();
        assert_eq!(ui.get_current_key(), "root");
    }
}
