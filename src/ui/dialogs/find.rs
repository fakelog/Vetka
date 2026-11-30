use slint::{ComponentHandle, ModelRc, VecModel};
use std::{cell::RefCell, rc::Rc};

use super::{ContentKind, FindWindow, ObjectPickerDialog, ResolvedObject, SearchResultItem};
use crate::{
    app::{
        contracts::{
            AppError, ContainerId, DirectoryError, DirectoryErrorCode, DomainInfo, EffectiveAccess,
            Entry, LoadState, ObjectAction, ObjectId, SavedQuery, SearchCommand, SearchSpec,
            ValidationField, WindowId, WindowRequest, WindowResult, WindowTarget,
        },
        ports::DirectoryReadPort,
        search::{SearchState, find_criteria},
    },
    directory::DirectoryReader,
};

const LEGACY_ORIGIN: WindowId = WindowId(0);

/// Compatibility read adapter for callers using the public directory traits.
struct LegacyReader<D>(Rc<RefCell<D>>);

impl<D: DirectoryReader> DirectoryReadPort for LegacyReader<D> {
    fn root(&self) -> Result<Entry, DirectoryError> {
        Ok(self.0.borrow().root())
    }

    fn children(&self, container: ContainerId) -> Result<Vec<Entry>, DirectoryError> {
        Ok(self.0.borrow().children(&container.0))
    }

    fn lookup(&self, id: ObjectId) -> Result<Option<Entry>, DirectoryError> {
        Ok(self.0.borrow().lookup(&id))
    }

    fn find(&self, spec: SearchSpec) -> Result<Vec<Entry>, DirectoryError> {
        match spec {
            SearchSpec::Quick { query } => Ok(self.0.borrow().search(&query)),
            SearchSpec::Ldap { scope, expression } => {
                Ok(self
                    .0
                    .borrow()
                    .evaluate_query(&scope.container.0, scope.subtree, &expression))
            }
            SearchSpec::Criteria {
                scope,
                kind,
                name,
                description,
            } => find_criteria(self, scope, kind, &name, &description),
        }
    }

    fn domain_info(&self) -> Result<DomainInfo, DirectoryError> {
        Ok(self.0.borrow().domain_info())
    }

    fn calculate_effective_access(
        &self,
        object_id: &ObjectId,
        trustee: &str,
    ) -> Result<EffectiveAccess, DirectoryError> {
        Ok(self
            .0
            .borrow()
            .calculate_effective_access(object_id, trustee))
    }

    fn saved_queries(&self) -> Result<Vec<SavedQuery>, DirectoryError> {
        Ok(self.0.borrow().saved_queries())
    }
}

pub struct FindWindowController;

impl FindWindowController {
    pub fn show<D: DirectoryReader + 'static>(
        directory: Rc<RefCell<D>>,
        on_open_properties: impl Fn(ObjectId) + 'static,
        on_move: impl Fn(ObjectId) + 'static,
        on_delete: impl Fn(ObjectId) + 'static,
    ) -> Result<FindWindow, slint::PlatformError> {
        Self::show_with_port(
            LegacyReader(directory),
            LEGACY_ORIGIN,
            move |request| match request.target {
                WindowTarget::Properties { id } => on_open_properties(id),
                WindowTarget::ObjectAction {
                    id,
                    action: ObjectAction::Move,
                } => on_move(id),
                WindowTarget::ObjectAction {
                    id,
                    action: ObjectAction::Delete,
                } => on_delete(id),
                _ => {}
            },
        )
    }

    pub(crate) fn show_for_origin<D: DirectoryReader + 'static>(
        directory: Rc<RefCell<D>>,
        origin: WindowId,
        on_request: impl Fn(WindowRequest) + 'static,
    ) -> Result<FindWindow, slint::PlatformError> {
        Self::show_with_port(LegacyReader(directory), origin, on_request)
    }

    pub(crate) fn show_with_port<P: DirectoryReadPort + 'static>(
        provider: P,
        origin: WindowId,
        on_request: impl Fn(WindowRequest) + 'static,
    ) -> Result<FindWindow, slint::PlatformError> {
        let window = FindWindow::new()?;
        let provider = Rc::new(provider);
        let state = Rc::new(RefCell::new(SearchState::new(origin)));
        let scope_name = provider.root().map_or_else(
            |_| "Весь каталог".into(),
            |root| format!("Весь каталог ({})", root.name),
        );
        window.set_scope_name(scope_name.as_str().into());

        window.on_find_now({
            let weak = window.as_weak();
            let provider = Rc::clone(&provider);
            let state = Rc::clone(&state);
            move || {
                let Some(window) = weak.upgrade() else { return };
                window.set_selected_item_id("".into());
                window.set_search_state(ContentKind::Loading);
                let spec = SearchState::spec_for_form(
                    provider.as_ref(),
                    window.get_find_type_index(),
                    window.get_use_ldap(),
                    &window.get_name_filter(),
                    &window.get_description_filter(),
                    &window.get_ldap_filter(),
                );
                let mut state = state.borrow_mut();
                match spec {
                    Ok(spec) => {
                        let _ = state.dispatch(provider.as_ref(), SearchCommand::Run(spec));
                        render_find(&window, &state);
                    }
                    Err(error) => {
                        let _ = state.dispatch(provider.as_ref(), SearchCommand::Clear);
                        window.set_results(ModelRc::default());
                        window.set_search_state(ContentKind::Error);
                        window.set_status_text(search_error_message(&error).into());
                    }
                }
            }
        });

        window.on_clear_all({
            let weak = window.as_weak();
            let provider = Rc::clone(&provider);
            let state = Rc::clone(&state);
            move || {
                let Some(window) = weak.upgrade() else { return };
                window.set_name_filter("".into());
                window.set_description_filter("".into());
                window.set_selected_item_id("".into());
                let mut state = state.borrow_mut();
                let _ = state.dispatch(provider.as_ref(), SearchCommand::Clear);
                render_find(&window, &state);
            }
        });

        window.on_browse_scope({
            let weak = window.as_weak();
            move || {
                if let Some(window) = weak.upgrade() {
                    window.set_scope_name(scope_name.as_str().into());
                }
            }
        });
        window.on_item_selected({
            let weak = window.as_weak();
            move |id| {
                if let Some(window) = weak.upgrade() {
                    window.set_selected_item_id(id);
                }
            }
        });

        let request = Rc::new(move |id: slint::SharedString, action| {
            let request = state
                .borrow()
                .request_for_result(ObjectId::from(id.as_str()), action);
            if let Some(request) = request {
                on_request(request);
            }
        });
        window.on_open_properties({
            let request = Rc::clone(&request);
            move |id| request(id, None)
        });
        window.on_move_item({
            let request = Rc::clone(&request);
            move |id| request(id, Some(ObjectAction::Move))
        });
        window.on_delete_item(move |id| request(id, Some(ObjectAction::Delete)));
        window.on_close_window({
            let weak = window.as_weak();
            move || {
                if let Some(window) = weak.upgrade() {
                    let _ = window.hide();
                }
            }
        });

        window.show()?;
        Ok(window)
    }
}

fn render_find(window: &FindWindow, state: &SearchState) {
    let results = &state.snapshot().results;
    window.set_search_state(content_state(results));
    let (status, rows) = match results {
        LoadState::Ready(rows) => (
            format!("Найдено объектов: {}", rows.len()),
            rows.iter()
                .map(|entry| SearchResultItem {
                    id: entry.id.as_str().into(),
                    name: entry.name.as_str().into(),
                    kind: entry.kind.display_name().into(),
                    description: entry.description.as_str().into(),
                    container_path: state
                        .parent_name(&entry.id)
                        .unwrap_or("vetka.example")
                        .into(),
                    is_selected: false,
                })
                .collect(),
        ),
        LoadState::Empty(_) => ("Найдено объектов: 0".into(), Vec::new()),
        LoadState::Failed(error) => (search_error_message(error).into(), Vec::new()),
        _ => ("Готово".into(), Vec::new()),
    };
    window.set_status_text(status.into());
    window.set_results(ModelRc::new(VecModel::from(rows)));
}

pub struct ObjectPickerDialogController;

impl ObjectPickerDialogController {
    pub fn show<D: DirectoryReader + 'static>(
        directory: Rc<RefCell<D>>,
        on_selected: impl Fn(Vec<ObjectId>) + 'static,
    ) -> Result<ObjectPickerDialog, slint::PlatformError> {
        Self::show_with_port(LegacyReader(directory), LEGACY_ORIGIN, move |result| {
            if let WindowResult::ObjectsSelected { ids, .. } = result {
                on_selected(ids);
            }
        })
    }

    pub(crate) fn show_for_origin<D: DirectoryReader + 'static>(
        directory: Rc<RefCell<D>>,
        origin: WindowId,
        on_result: impl Fn(WindowResult) + 'static,
    ) -> Result<ObjectPickerDialog, slint::PlatformError> {
        Self::show_with_port(LegacyReader(directory), origin, on_result)
    }

    pub(crate) fn show_with_port<P: DirectoryReadPort + 'static>(
        provider: P,
        origin: WindowId,
        on_result: impl Fn(WindowResult) + 'static,
    ) -> Result<ObjectPickerDialog, slint::PlatformError> {
        let dialog = ObjectPickerDialog::new()?;
        let provider = Rc::new(provider);
        let state = Rc::new(RefCell::new(SearchState::new(origin)));
        dialog.on_check_names({
            let weak = dialog.as_weak();
            let provider = Rc::clone(&provider);
            let state = Rc::clone(&state);
            move || {
                let Some(dialog) = weak.upgrade() else { return };
                dialog.set_check_state(ContentKind::Loading);
                let mut state = state.borrow_mut();
                let _ = state.dispatch(
                    provider.as_ref(),
                    SearchCommand::ResolveNames {
                        origin,
                        input: dialog.get_input_names().into(),
                    },
                );
                render_picker(&dialog, &state);
            }
        });
        dialog.on_input_edited({
            let weak = dialog.as_weak();
            let state = Rc::clone(&state);
            move || {
                if let Some(dialog) = weak.upgrade() {
                    let mut state = state.borrow_mut();
                    state.clear_resolution();
                    render_picker(&dialog, &state);
                }
            }
        });

        // An already completed dialog cannot deliver a second result to its initiator.
        let completed = Rc::new(std::cell::Cell::new(false));
        let on_result = Rc::new(on_result);
        dialog.on_ok({
            let weak = dialog.as_weak();
            let on_result = Rc::clone(&on_result);
            let completed = Rc::clone(&completed);
            move || {
                let Some(dialog) = weak.upgrade() else { return };
                if completed.get() {
                    return;
                }
                let result = state
                    .borrow_mut()
                    .dispatch(provider.as_ref(), SearchCommand::AcceptResolved { origin });
                match result {
                    Ok(Some(result)) => {
                        completed.set(true);
                        let _ = dialog.hide();
                        on_result(result);
                    }
                    Ok(None) => {}
                    Err(_) => dialog.set_status_message(
                        "Нет успешно сопоставленных объектов для выбора".into(),
                    ),
                }
            }
        });

        let cancel = Rc::new(move || {
            if !completed.replace(true) {
                on_result(WindowResult::Cancelled { origin });
            }
        });
        dialog.on_cancel({
            let weak = dialog.as_weak();
            let cancel = Rc::clone(&cancel);
            move || {
                if let Some(dialog) = weak.upgrade() {
                    let _ = dialog.hide();
                    cancel();
                }
            }
        });
        dialog.window().on_close_requested(move || {
            cancel();
            slint::CloseRequestResponse::HideWindow
        });

        dialog.on_select_object_types({
            let weak = dialog.as_weak();
            move || {
                if let Some(dialog) = weak.upgrade() {
                    dialog.set_object_types_summary(
                        "Пользователи, Группы, Компьютеры (Все типы)".into(),
                    );
                }
            }
        });
        dialog.on_select_locations({
            let weak = dialog.as_weak();
            move || {
                if let Some(dialog) = weak.upgrade() {
                    dialog.set_location_summary("vetka.example (Корневой домен)".into());
                }
            }
        });

        dialog.show()?;
        Ok(dialog)
    }
}

fn render_picker(dialog: &ObjectPickerDialog, state: &SearchState) {
    let mut matched = 0;
    let rows: Vec<_> = state
        .snapshot()
        .resolved_names
        .iter()
        .map(|entry| match &entry.object {
            Some(object) => {
                matched += 1;
                ResolvedObject {
                    id: object.id.as_str().into(),
                    name: object.name.as_str().into(),
                    display_name: state.display_name(&object.id).unwrap_or("").into(),
                    kind: object.kind.display_name().into(),
                    matched: true,
                }
            }
            None => ResolvedObject {
                id: "".into(),
                name: entry.input.as_str().into(),
                display_name: "Имя не найдено в каталоге".into(),
                kind: "-".into(),
                matched: false,
            },
        })
        .collect();
    let status = match state.resolution() {
        LoadState::Ready(()) | LoadState::Empty(_) => {
            format!("Проверено имен: {}. Найдено: {}.", rows.len(), matched)
        }
        LoadState::Failed(error) => search_error_message(error).into(),
        _ => String::new(),
    };
    dialog.set_check_state(content_state(state.resolution()));
    dialog.set_matched_count(matched);
    dialog.set_status_message(status.into());
    dialog.set_resolved_items(ModelRc::new(VecModel::from(rows)));
}

fn content_state<T>(state: &LoadState<T>) -> ContentKind {
    match state {
        LoadState::Idle => ContentKind::Idle,
        LoadState::Loading => ContentKind::Loading,
        LoadState::Ready(_) => ContentKind::Ready,
        LoadState::Empty(_) => ContentKind::Empty,
        LoadState::Failed(_) => ContentKind::Error,
    }
}

fn search_error_message(error: &AppError) -> &'static str {
    match error {
        AppError::Validation {
            field: ValidationField::Name,
            ..
        } => "Введите хотя бы одно имя для проверки",
        AppError::OperationFailed {
            code: DirectoryErrorCode::PermissionDenied,
            ..
        } => "Недостаточно прав для чтения каталога",
        AppError::OperationFailed {
            code: DirectoryErrorCode::Unavailable,
            ..
        } => "Каталог недоступен. Повторите попытку.",
        _ => "Не удалось получить данные каталога",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::contracts::DirectoryOperation, directory::DemoDirectory};
    use slint::{
        Model, PhysicalSize,
        platform::{
            Platform, PointerEventButton, WindowAdapter, WindowEvent,
            software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
        },
    };

    struct Headless;

    impl Platform for Headless {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
            Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
        }
    }

    fn init() {
        slint::platform::set_platform(Box::new(Headless)).unwrap();
    }

    #[test]
    fn search_layout_find_can_start_search_at_minimum_size() {
        init();
        let window =
            FindWindowController::show_with_port(DemoDirectory::new(), WindowId(42), |_| {})
                .unwrap();
        window.window().set_size(PhysicalSize::new(620, 460));
        window
            .window()
            .dispatch_event(WindowEvent::WindowActiveChanged(true));
        window.set_name_filter("неизвестное имя".into());
        assert_eq!(window.get_search_state(), ContentKind::Idle);
        let position = slint::LogicalPosition::new(565.0, 426.0);
        window
            .window()
            .dispatch_event(WindowEvent::PointerMoved { position });
        window.window().dispatch_event(WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        });
        window
            .window()
            .dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        assert_eq!(window.get_search_state(), ContentKind::Empty);
    }

    #[test]
    fn search_layout_find_preserves_ldap_when_provider_fails() {
        init();
        let window = FindWindowController::show_with_port(
            DeniedReader(DemoDirectory::new()),
            WindowId(42),
            |_| {},
        )
        .unwrap();
        window.window().set_size(PhysicalSize::new(620, 460));
        let ldap = format!("(description={})", "Очень длинное значение ".repeat(45));
        window.set_use_ldap(true);
        window.set_ldap_filter(ldap.as_str().into());
        window.invoke_find_now();
        assert_eq!(window.get_search_state(), ContentKind::Error);
        assert_eq!(window.get_ldap_filter(), ldap.as_str());
        assert!(window.get_find_available());
        assert_eq!(window.get_results().row_count(), 0);
    }

    #[test]
    fn search_layout_picker_exposes_partial_matches_and_returns_once() {
        init();
        let origin = WindowId(42);
        let results = Rc::new(RefCell::new(Vec::new()));
        let results_for_callback = Rc::clone(&results);
        let picker = ObjectPickerDialogController::show_with_port(
            DemoDirectory::new(),
            origin,
            move |result| results_for_callback.borrow_mut().push(result),
        )
        .unwrap();
        picker.window().set_size(PhysicalSize::new(480, 380));
        assert!(picker.get_check_available());
        assert!(!picker.get_selection_available());
        picker.set_input_names("iorlov; missing-name".into());
        picker.invoke_check_names();
        let names = picker.get_resolved_items();
        assert_eq!(names.row_count(), 2);
        assert!(names.row_data(0).unwrap().matched);
        assert!(!names.row_data(1).unwrap().matched);
        assert!(picker.get_selection_available());
        picker.invoke_ok();
        picker.invoke_ok();
        picker.invoke_cancel();
        assert_eq!(
            *results.borrow(),
            [WindowResult::ObjectsSelected {
                origin,
                ids: vec!["ivan".into()],
            }]
        );
    }

    struct DeniedReader(DemoDirectory);

    impl DirectoryReadPort for DeniedReader {
        fn root(&self) -> Result<Entry, DirectoryError> {
            DirectoryReadPort::root(&self.0)
        }
        fn children(&self, container: ContainerId) -> Result<Vec<Entry>, DirectoryError> {
            DirectoryReadPort::children(&self.0, container)
        }
        fn lookup(&self, id: ObjectId) -> Result<Option<Entry>, DirectoryError> {
            DirectoryReadPort::lookup(&self.0, id)
        }
        fn find(&self, _spec: SearchSpec) -> Result<Vec<Entry>, DirectoryError> {
            Err(DirectoryError::new(
                DirectoryOperation::Find,
                DirectoryErrorCode::PermissionDenied,
            ))
        }
        fn domain_info(&self) -> Result<DomainInfo, DirectoryError> {
            DirectoryReadPort::domain_info(&self.0)
        }
        fn calculate_effective_access(
            &self,
            id: &ObjectId,
            trustee: &str,
        ) -> Result<EffectiveAccess, DirectoryError> {
            DirectoryReadPort::calculate_effective_access(&self.0, id, trustee)
        }
        fn effective_access_report(
            &self,
            id: &ObjectId,
            trustee: &str,
        ) -> Result<crate::domain::EffectiveAccess, DirectoryError> {
            DirectoryReadPort::effective_access_report(&self.0, id, trustee)
        }
        fn saved_queries(&self) -> Result<Vec<SavedQuery>, DirectoryError> {
            DirectoryReadPort::saved_queries(&self.0)
        }
    }
}
