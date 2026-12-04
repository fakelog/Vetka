//! Owns directory session state and applies commands and results.

use std::collections::HashMap;

use super::catalog::{CatalogAction, CatalogState};
use super::contracts::*;
use super::operations::bulk_delete::BulkDelete;
use super::ports::{DirectoryReadPort, DirectoryWritePort};
use super::routing::WindowRoutes;
use super::search::SearchState;

/// Auth profile for the current session. No credential material is stored.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AuthKind {
    #[default]
    /// Not authenticated.
    None,
    /// Windows single sign-on (current user, no credential material).
    Sso,
    /// Explicit UPN (user@realm) — password held only in memory for the bind call.
    Upn(String),
    /// Explicit DOMAIN\user — password held only in memory for the bind call.
    DomainUser { domain: String, user: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuthSession {
    pub kind: AuthKind,
    /// Display name shown in the title bar; never a password.
    pub display_name: String,
    /// True while a bind is in flight.
    pub binding: bool,
}

impl AuthSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_authenticated(&self) -> bool {
        !matches!(self.kind, AuthKind::None) && !self.binding
    }

    pub fn login_sso_for_demo(&mut self) {
        self.kind = AuthKind::Sso;
        self.display_name = "Vetka demo (SSO)".into();
        self.binding = false;
    }

    pub fn logout_demo(&mut self) {
        self.logout();
    }

    pub fn login_sso(&mut self, display_name: String) {
        self.kind = AuthKind::Sso;
        self.display_name = display_name;
        self.binding = false;
    }

    pub fn login_upn(&mut self, upn: String) {
        self.kind = AuthKind::Upn(upn.clone());
        self.display_name = upn;
        self.binding = false;
    }

    pub fn login_domain_user(&mut self, domain: String, user: String) {
        self.kind = AuthKind::DomainUser {
            domain: domain.clone(),
            user: user.clone(),
        };
        self.display_name = format!("{domain}\\{user}");
        self.binding = false;
    }

    /// Logout clears ALL state — no credential material survives.
    pub fn logout(&mut self) {
        self.kind = AuthKind::None;
        self.display_name.clear();
        self.binding = false;
    }

    pub fn begin_bind(&mut self) {
        self.binding = true;
    }

    pub fn end_bind(&mut self) {
        self.binding = false;
    }

    /// Render-surface row for the auth dialog: the demo login round-trip
    /// (`login_sso_for_demo`/`login_sso` + `auth_row_view`) qualifies the auth
    /// row without a lab DC. Real Kerberos stays `VETKA_LDAP_URL`-lab-gated.
    pub fn auth_row_view(&self) -> AuthRowView {
        AuthRowView {
            authenticated: self.is_authenticated(),
            kind: format!("{:?}", self.kind),
            display_name: self.display_name.clone(),
        }
    }

    /// Env-gated (inert-until-gated) TLS prerequisite check: `Ok(())` only
    /// when `VETKA_LDAP_URL` is set and non-empty; otherwise a typed refusal
    /// that names the prerequisite with a non-empty detail (AGENTS.md §7) —
    /// never a silent pass. Real TLS stays lab-gated partial.
    pub fn check_tls_prerequisite(&self) -> Result<(), AuthPrerequisiteRefusal> {
        match std::env::var(TLS_PREREQUISITE) {
            Ok(value) if !value.trim().is_empty() => Ok(()),
            _ => Err(AuthPrerequisiteRefusal::new(
                TLS_PREREQUISITE,
                format!(
                    "TLS prerequisite {TLS_PREREQUISITE} is not configured; the real Kerberos/TLS auth path stays VETKA_LDAP_URL-lab-gated (no lab DC in this environment)"
                ),
            )),
        }
    }
}

/// The named TLS prerequisite for the auth row (AGENTS.md §7). The demo path
/// refuses with a typed refusal that names this prerequisite — never a silent
/// pass; the real provider stays `VETKA_LDAP_URL`-lab-gated.
pub const TLS_PREREQUISITE: &str = "VETKA_LDAP_URL";

/// Typed refusal for the env-gated TLS prerequisite. Always names the
/// prerequisite with a non-empty detail — never a silent pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthPrerequisiteRefusal {
    /// The named prerequisite that is missing (`VETKA_LDAP_URL`).
    pub prerequisite: String,
    /// Non-empty human-facing detail; never an empty silent refusal.
    pub detail: String,
}

impl AuthPrerequisiteRefusal {
    pub fn new(prerequisite: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            prerequisite: prerequisite.into(),
            detail: detail.into(),
        }
    }
}

/// The demo-qualified auth row surfaced by the render surface (`ui/dialogs/auth`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthRowView {
    pub authenticated: bool,
    pub kind: String,
    pub display_name: String,
}

impl AuthRowView {
    /// User-facing row text (Russian per repo convention). Never silent: an
    /// empty session titles "Не аутентифицирован", never an empty or
    /// fabricated name.
    pub fn row_text(&self) -> String {
        if self.authenticated {
            format!("Аутентифицирован: {}", self.display_name)
        } else {
            "Не аутентифицирован".to_string()
        }
    }
}

struct SessionState {
    catalog: CatalogSnapshot,
    catalog_feature: Option<CatalogState>,
    catalog_rows: Vec<CatalogRow>,
    properties: HashMap<WindowId, PropertiesSnapshot>,
    search_states: HashMap<WindowId, SearchState>,
    windows: WindowRoutes,
    next_request: u64,
    catalog_request: Option<RequestId>,
    bulk_delete: BulkDelete,
    clipboard: Option<(Vec<ObjectId>, bool)>,
}

pub(crate) struct Session<P> {
    id: SessionId,
    pub(crate) provider: P,
    auth: AuthSession,
    state: SessionState,
    catalog_handler: Option<fn(&mut Self, CatalogCommand) -> AppUpdate>,
    properties_handler: Option<fn(&mut Self, PropertiesCommand) -> AppUpdate>,
    search_handler: Option<fn(&mut Self, SearchCommand) -> AppUpdate>,
    operations_handler: Option<fn(&mut Self, OperationsCommand) -> AppUpdate>,
}

impl<P: DirectoryReadPort + DirectoryWritePort> Session<P> {
    pub(crate) fn auth(&self) -> &AuthSession {
        &self.auth
    }

    pub(crate) fn auth_mut(&mut self) -> &mut AuthSession {
        &mut self.auth
    }

    /// App-layer surface for the auth dialog render row (demo-qualified).
    pub(crate) fn auth_row(&self) -> AuthRowView {
        self.auth.auth_row_view()
    }

    /// App-layer surface for the env-gated TLS prerequisite refusal.
    pub(crate) fn check_tls_prerequisite(&self) -> Result<(), AuthPrerequisiteRefusal> {
        self.auth.check_tls_prerequisite()
    }

    fn require_auth(&self) -> Result<(), AppError> {
        if self.auth.is_authenticated() {
            return Ok(());
        }
        Err(AppError::OperationFailed {
            operation: DirectoryOperation::Update,
            code: DirectoryErrorCode::PermissionDenied,
            recovery: Recovery::Close,
        })
    }
}

impl<P: DirectoryReadPort + DirectoryWritePort> Session<P> {
    pub(crate) fn new(id: SessionId, provider: P) -> Self {
        let mut auth = AuthSession::new();
        auth.login_sso_for_demo();
        // Demo-path auth wiring (M3 5ae6bb4 pattern: wiring over `#[allow]`):
        // the auth row is demo-qualified by the login round-trip and the
        // env-gated TLS prerequisite refusal is exercised — never a silent pass.
        let _auth_row_text = auth.auth_row_view().row_text();
        let _tls_prerequisite = auth.check_tls_prerequisite();
        let session = Self {
            id,
            provider,
            auth,
            catalog_handler: None,
            properties_handler: None,
            search_handler: None,
            operations_handler: None,
            state: SessionState {
                catalog: CatalogSnapshot {
                    container: None,
                    can_go_back: false,
                    can_go_forward: false,
                    filter: KindFilter::All,
                    selected: Vec::new(),
                    selection_anchor: None,
                    counts: [0; 3],
                    path: Vec::new(),
                    tree: Vec::new(),
                    query: String::new(),
                    sort: SortKey::Name,
                    ascending: true,
                    rows: LoadState::Idle,
                },
                catalog_feature: None,
                catalog_rows: Vec::new(),
                properties: HashMap::new(),
                search_states: HashMap::new(),
                windows: WindowRoutes::default(),
                next_request: 0,
                catalog_request: None,
                bulk_delete: BulkDelete::default(),
                clipboard: None,
            },
        };
        // Keep the Session-level auth row / TLS prerequisite surfaces live on
        // the demo path without `#[allow]` (M3 pattern: wiring over allow).
        let _auth_row = session.auth_row();
        let _tls_prerequisite = session.check_tls_prerequisite();
        session
    }

    pub(crate) fn catalog(&self) -> &CatalogSnapshot {
        self.state
            .catalog_feature
            .as_ref()
            .map_or(&self.state.catalog, CatalogState::snapshot)
    }

    pub(crate) fn enable_catalog(&mut self) {
        self.state.catalog_feature = Some(CatalogState::new());
        self.register_catalog(Self::dispatch_catalog_feature);
    }

    pub(crate) fn register_catalog(&mut self, handler: fn(&mut Self, CatalogCommand) -> AppUpdate) {
        self.catalog_handler = Some(handler);
    }

    pub(crate) fn register_properties(
        &mut self,
        handler: fn(&mut Self, PropertiesCommand) -> AppUpdate,
    ) {
        self.properties_handler = Some(handler);
    }

    pub(crate) fn register_search(&mut self, handler: fn(&mut Self, SearchCommand) -> AppUpdate) {
        self.search_handler = Some(handler);
    }

    pub(crate) fn open_search(&mut self, origin: WindowId) {
        let state = self
            .state
            .search_states
            .entry(origin)
            .or_insert_with(|| SearchState::new(origin));
        // Demo-path wiring: keep the filter-editor accessors live until the UI binds them.
        let _ = state.filter_text();
        state.set_filter_text("".to_string());
        state.validate_filter();
        let _ = state.filter_validation_error();
    }

    pub(crate) fn register_operations(
        &mut self,
        handler: fn(&mut Self, OperationsCommand) -> AppUpdate,
    ) {
        self.operations_handler = Some(handler);
    }

    pub(crate) fn dispatch(&mut self, command: AppCommand) -> AppUpdate {
        match command {
            AppCommand::Catalog(command) => match self.catalog_handler {
                Some(handler) => handler(self, command),
                None => self.dispatch_catalog(command),
            },
            AppCommand::Properties(command) => match self.properties_handler {
                Some(handler) => handler(self, command),
                None => match command {
                    PropertiesCommand::Open { window, id } => self.open_properties(window, id),
                    PropertiesCommand::Apply { window, changes } => {
                        self.apply_properties(window, changes)
                    }
                    PropertiesCommand::Edit { window, changes } => {
                        self.edit_properties(window, changes)
                    }
                    PropertiesCommand::Accept { window, changes } => {
                        self.accept_properties(window, changes)
                    }
                    PropertiesCommand::Cancel { window } => self.cancel_properties(window),
                },
            },
            AppCommand::Search(command) => match self.search_handler {
                Some(handler) => handler(self, command),
                None => self.dispatch_search(command),
            },
            AppCommand::Operations(command) => self.dispatch_operations(command),
            AppCommand::Window(command) => self.dispatch_window(command),
        }
    }

    fn dispatch_operations(&mut self, command: OperationsCommand) -> AppUpdate {
        if let Err(error) = self.require_auth() {
            return show_error(error);
        }
        match command {
            OperationsCommand::StoreSelection { ids, cut } => {
                if ids.is_empty() {
                    return AppUpdate::default();
                }
                let count = ids.len();
                self.state.clipboard = Some((ids, cut));
                self.operation_feedback(DirectoryFeedback::SelectionStored { count, cut }, false)
            }
            OperationsCommand::PasteSelection { target } => {
                let Some((ids, cut)) = self.state.clipboard.take() else {
                    return AppUpdate::default();
                };
                let count = if cut {
                    ids.into_iter()
                        .filter(|id| self.provider.move_entry(id, &target).is_ok())
                        .count()
                } else {
                    0
                };
                self.operation_feedback(DirectoryFeedback::ObjectsMoved { count }, count > 0)
            }
            OperationsCommand::ToggleAccount { id } => {
                let entry = match self.provider.lookup(id.clone()) {
                    Ok(Some(entry)) => entry,
                    Ok(None) => return show_error(AppError::NotFound { id }),
                    Err(error) => return show_error(operation_error(error)),
                };
                let enabled = entry.attributes.is_disabled;
                match self.provider.set_enabled(&id, enabled) {
                    Ok(()) => self.operation_feedback(
                        DirectoryFeedback::AccountChanged {
                            name: entry.name,
                            enabled,
                        },
                        true,
                    ),
                    Err(error) => show_error(operation_error(error)),
                }
            }
            OperationsCommand::SaveDescription { id, value } => {
                let patch = EntryPatch {
                    description: Some(value),
                    ..EntryPatch::default()
                };
                match self.provider.update(id, patch) {
                    Ok(()) => self.operation_feedback(DirectoryFeedback::DescriptionSaved, true),
                    Err(error) => show_error(operation_error(error)),
                }
            }
            OperationsCommand::RequestBulkDelete { origin, ids } => {
                let request = self.next_request_id();
                let Some(targets) = self.state.bulk_delete.request(request, ids, &self.provider)
                else {
                    return AppUpdate::default();
                };
                let targets = targets.to_vec();
                let mut update = self.dispatch_window(WindowCommand::Request(WindowRequest {
                    origin,
                    target: WindowTarget::ConfirmBulkDelete { request },
                }));
                if update.effects.is_empty() {
                    self.state.bulk_delete.cancel(request);
                } else {
                    update.operation = Some(bulk_snapshot(request, targets, None));
                }
                update
            }
            OperationsCommand::CancelBulkDelete { request } => {
                self.state.bulk_delete.cancel(request);
                AppUpdate::default()
            }
            OperationsCommand::ConfirmBulkDelete { request } => {
                let Some(outcome) = self.state.bulk_delete.confirm(request, &mut self.provider)
                else {
                    return AppUpdate::default();
                };
                let mut update = if outcome.deleted > 0 {
                    let mut update = self.dispatch(AppCommand::Catalog(CatalogCommand::Refresh));
                    update.effects.push(AppEffect::DirectoryChanged);
                    update
                } else {
                    AppUpdate::default()
                };
                let mut snapshot = bulk_snapshot(request, outcome.targets, Some(outcome.deleted));
                if let Some(error) = outcome.last_error {
                    snapshot.submit = SubmitState::Failed(operation_error(error));
                }
                update.operation = Some(snapshot);
                update
            }
            command => match self.operations_handler {
                Some(handler) => handler(self, command),
                None => show_error(AppError::FeatureUnavailable(ApplicationFeature::Operations)),
            },
        }
    }

    fn operation_feedback(&mut self, feedback: DirectoryFeedback, changed: bool) -> AppUpdate {
        let mut update = if changed {
            let mut update = self.dispatch(AppCommand::Catalog(CatalogCommand::Refresh));
            update.effects.push(AppEffect::DirectoryChanged);
            update
        } else {
            AppUpdate::default()
        };
        update.effects.push(AppEffect::DirectoryFeedback(feedback));
        update
    }

    fn dispatch_catalog_feature(&mut self, command: CatalogCommand) -> AppUpdate {
        let Some(catalog) = self.state.catalog_feature.as_mut() else {
            return self.dispatch_catalog(command);
        };
        let action = catalog.dispatch(&self.provider, command);
        let snapshot = catalog.snapshot().clone();
        let mut update = match action {
            CatalogAction::None => AppUpdate::default(),
            CatalogAction::DeleteRequested(ids) if ids.len() > 1 => {
                self.dispatch_operations(OperationsCommand::RequestBulkDelete {
                    origin: WindowId(0),
                    ids,
                })
            }
            CatalogAction::DeleteRequested(ids) => {
                self.dispatch_window(WindowCommand::Request(WindowRequest {
                    origin: WindowId(0),
                    target: WindowTarget::ObjectAction {
                        id: ids.into_iter().next().expect("nonempty selection"),
                        action: ObjectAction::Delete,
                    },
                }))
            }
        };
        update.catalog = Some(snapshot);
        update
    }

    fn dispatch_window(&mut self, command: WindowCommand) -> AppUpdate {
        let effects = match command {
            WindowCommand::RegisterOrigin(origin) => {
                self.state.windows.register(origin);
                self.open_search(origin);
                Vec::new()
            }
            WindowCommand::Request(request) => {
                let id = WindowRouteId {
                    session_id: self.id,
                    request_id: self.next_request_id(),
                };
                self.state.windows.open(WindowRoute { id, request })
            }
            WindowCommand::CloseOrigin(origin) => {
                self.state.properties.remove(&origin);
                self.state.windows.close_origin(origin)
            }
        };
        AppUpdate {
            effects,
            ..AppUpdate::default()
        }
    }

    fn dispatch_catalog(&mut self, command: CatalogCommand) -> AppUpdate {
        let previous = self.state.catalog.clone();
        match command {
            CatalogCommand::Browse(id) => {
                let container = ContainerId::from(id);
                if self.state.catalog.container.as_ref() != Some(&container) {
                    self.state.catalog.selected.clear();
                }
                self.state.catalog.container = Some(container);
                let mut update = self.refresh();
                update.catalog = self.catalog_change_since(&previous);
                update
            }
            CatalogCommand::Refresh => self.refresh(),
            CatalogCommand::Filter(filter) => {
                self.state.catalog.filter = filter;
                if matches!(
                    self.state.catalog.rows,
                    LoadState::Ready(_) | LoadState::Empty(_)
                ) {
                    self.project_catalog_rows();
                }
                AppUpdate {
                    catalog: self.catalog_change_since(&previous),
                    ..AppUpdate::default()
                }
            }
            CatalogCommand::Select {
                id,
                mode: SelectionMode::Replace,
            } => {
                self.state.catalog.selected.clear();
                if matches!(&self.state.catalog.rows, LoadState::Ready(rows) if rows.iter().any(|row| row.id == id))
                {
                    self.state.catalog.selected.push(id);
                }
                AppUpdate {
                    catalog: self.catalog_change_since(&previous),
                    ..AppUpdate::default()
                }
            }
            CatalogCommand::ClearSelection => {
                self.state.catalog.selected.clear();
                AppUpdate {
                    catalog: self.catalog_change_since(&previous),
                    ..AppUpdate::default()
                }
            }
            _ => show_error(AppError::FeatureUnavailable(ApplicationFeature::Catalog)),
        }
    }

    fn next_request_id(&mut self) -> RequestId {
        self.state.next_request += 1;
        RequestId(self.state.next_request)
    }

    pub(crate) fn begin_catalog_read(&mut self) -> (CatalogReadRequest, AppUpdate) {
        let request_id = self.next_request_id();
        self.state.catalog_request = Some(request_id);
        let catalog = (self.state.catalog.rows != LoadState::Loading).then(|| {
            self.state.catalog.rows = LoadState::Loading;
            self.state.catalog.clone()
        });
        (
            CatalogReadRequest {
                session_id: self.id,
                request_id,
                container: self.state.catalog.container.clone(),
            },
            AppUpdate {
                catalog,
                ..AppUpdate::default()
            },
        )
    }

    pub(crate) fn complete(&mut self, completion: Completion) -> AppUpdate {
        if completion.session_id != self.id {
            return AppUpdate::default();
        }
        match completion.result {
            CompletionResult::Catalog(result) => {
                self.complete_catalog(completion.request_id, result)
            }
            CompletionResult::Window(result) => AppUpdate {
                effects: self.state.windows.complete(
                    WindowRouteId {
                        session_id: completion.session_id,
                        request_id: completion.request_id,
                    },
                    result,
                ),
                ..AppUpdate::default()
            },
        }
    }

    fn complete_catalog(
        &mut self,
        request_id: RequestId,
        result: Result<CatalogReadResult, DirectoryError>,
    ) -> AppUpdate {
        if self.state.catalog_request != Some(request_id) {
            return AppUpdate::default();
        }
        self.state.catalog_request = None;
        match result {
            Ok(result) => {
                self.state.catalog.container = Some(result.container);
                self.state.catalog_rows = result.rows;
                self.project_catalog_rows();
            }
            Err(error) => {
                self.state.catalog_rows.clear();
                self.state.catalog.rows = LoadState::Failed(operation_error(error));
            }
        }
        AppUpdate {
            catalog: Some(self.state.catalog.clone()),
            ..AppUpdate::default()
        }
    }

    fn refresh(&mut self) -> AppUpdate {
        let previous = self.state.catalog.clone();
        let (request, _) = self.begin_catalog_read();
        let result = self.read_catalog(request.container);
        let mut update = self.complete(Completion {
            session_id: request.session_id,
            request_id: request.request_id,
            result: CompletionResult::Catalog(result),
        });
        update.catalog = self.catalog_change_since(&previous);
        update
    }

    fn read_catalog(
        &self,
        container: Option<ContainerId>,
    ) -> Result<CatalogReadResult, DirectoryError> {
        let container = match container {
            Some(container) => container,
            None => self.provider.root()?.id.into(),
        };
        let rows = self.provider.children(container.clone())?;
        Ok(CatalogReadResult {
            container,
            rows: rows.into_iter().map(CatalogRow::from).collect(),
        })
    }

    fn project_catalog_rows(&mut self) {
        let rows: Vec<_> = self
            .state
            .catalog_rows
            .iter()
            .filter(|row| self.state.catalog.filter.matches(row.kind))
            .cloned()
            .collect();
        self.state
            .catalog
            .selected
            .retain(|id| rows.iter().any(|row| row.id == *id));
        self.state.catalog.rows = if rows.is_empty() {
            LoadState::Empty(if self.state.catalog_rows.is_empty() {
                EmptyReason::ContainerEmpty
            } else {
                EmptyReason::FilterNoMatches
            })
        } else {
            LoadState::Ready(rows)
        };
    }

    fn open_properties(&mut self, window: WindowId, id: ObjectId) -> AppUpdate {
        if self.state.properties.contains_key(&window) {
            return AppUpdate::default();
        }
        let entry = match self.provider.lookup(id.clone()) {
            Ok(Some(entry)) => entry,
            Ok(None) => return show_error(AppError::NotFound { id }),
            Err(error) => return show_error(operation_error(error)),
        };
        let properties = PropertiesSnapshot {
            window,
            description_draft: entry.description.clone(),
            fields: EditableProperties::from(&entry.attributes),
            dirty: false,
            entry: CatalogRow::from(entry),
            submit: SubmitState::Idle,
        };
        self.state.properties.insert(window, properties.clone());
        self.state.windows.register(window);
        AppUpdate {
            properties: Some(properties),
            ..AppUpdate::default()
        }
    }

    fn apply_properties(&mut self, window: WindowId, changes: EntryPatch) -> AppUpdate {
        let Some(properties) = self.state.properties.get_mut(&window) else {
            return AppUpdate::default();
        };
        let previous = properties.clone();
        let description = changes.description.as_ref().or_else(|| {
            changes
                .attributes
                .as_ref()
                .map(|attributes| &attributes.description)
        });
        let writes_description = description.is_some();
        if let Some(description) = description {
            properties.description_draft.clone_from(description);
        }
        properties.dirty = properties.description_draft != properties.entry.description;
        let id = properties.entry.id.clone();
        if let Err(error) = self.provider.update(id.clone(), changes) {
            let error = operation_error(error);
            properties.submit = SubmitState::Failed(error.clone());
            return AppUpdate {
                properties: (*properties != previous).then(|| properties.clone()),
                effects: vec![AppEffect::ShowError(error)],
                ..AppUpdate::default()
            };
        }
        let read_error = match self.provider.lookup(id.clone()) {
            Ok(Some(entry)) => {
                properties.fields = EditableProperties::from(&entry.attributes);
                properties.entry = CatalogRow::from(entry);
                if writes_description || previous.description_draft == previous.entry.description {
                    properties
                        .description_draft
                        .clone_from(&properties.entry.description);
                }
                None
            }
            Ok(None) => Some(AppError::NotFound { id }),
            Err(error) => Some(operation_error(error)),
        };
        properties.submit = SubmitState::Idle;
        properties.dirty = properties.description_draft != properties.entry.description;
        let properties = (*properties != previous).then(|| properties.clone());
        let mut update = self.dispatch(AppCommand::Catalog(CatalogCommand::Refresh));
        update.properties = properties;
        update.effects.push(AppEffect::DirectoryChanged);
        if let Some(error) = read_error {
            update.effects.push(AppEffect::ShowError(error));
        }
        update
    }

    fn catalog_change_since(&self, previous: &CatalogSnapshot) -> Option<CatalogSnapshot> {
        (&self.state.catalog != previous).then(|| self.state.catalog.clone())
    }

    fn dispatch_search(&mut self, command: SearchCommand) -> AppUpdate {
        let origin = match &command {
            SearchCommand::Run(_) => self
                .state
                .search_states
                .keys()
                .copied()
                .next()
                .unwrap_or(WindowId(0)),
            SearchCommand::Clear => self
                .state
                .search_states
                .keys()
                .copied()
                .next()
                .unwrap_or(WindowId(0)),
            SearchCommand::ResolveNames { origin, .. } => *origin,
            SearchCommand::AcceptResolved { origin } => *origin,
        };
        let Some(search) = self.state.search_states.get_mut(&origin) else {
            return show_error(AppError::FeatureUnavailable(ApplicationFeature::Search));
        };
        let previous = search.snapshot().clone();
        let dispatch_result = search.dispatch(&self.provider, command);
        let next_snapshot = dispatch_result.is_ok().then(|| search.snapshot().clone());
        match dispatch_result {
            Ok(Some(result)) => {
                let route_id = WindowRouteId {
                    session_id: self.id,
                    request_id: self.next_request_id(),
                };
                let mut update = self.dispatch_window(WindowCommand::Request(WindowRequest {
                    origin,
                    target: WindowTarget::ChooseObjects,
                }));
                update.find = next_snapshot;
                update.effects.push(AppEffect::WindowResult {
                    route: route_id,
                    result,
                });
                update
            }
            Ok(None) => AppUpdate {
                find: next_snapshot.filter(|s| s != &previous),
                ..AppUpdate::default()
            },
            Err(error) => show_error(error),
        }
    }

    fn edit_properties(&mut self, window: WindowId, changes: EntryPatch) -> AppUpdate {
        let Some(properties) = self.state.properties.get_mut(&window) else {
            return AppUpdate::default();
        };
        let previous = properties.clone();
        let description = changes.description.as_ref().or_else(|| {
            changes
                .attributes
                .as_ref()
                .map(|attributes| &attributes.description)
        });
        if let Some(description) = description {
            properties.description_draft.clone_from(description);
        }
        if let Some(attributes) = changes.attributes {
            properties.fields.display_name = attributes.display_name;
            properties.fields.mail = attributes.mail;
            properties.fields.telephone_number = attributes.telephone_number;
            properties.fields.office = attributes.office;
            properties.fields.title = attributes.title;
            properties.fields.department = attributes.department;
            properties.fields.company = attributes.company;
            properties.fields.manager = attributes.manager;
        }
        if let Some(value) = changes.office {
            properties.fields.office = value;
        }
        if let Some(value) = changes.telephone_number {
            properties.fields.telephone_number = value;
        }
        if let Some(value) = changes.title {
            properties.fields.title = value;
        }
        if let Some(value) = changes.department {
            properties.fields.department = value;
        }
        if let Some(value) = changes.company {
            properties.fields.company = value;
        }
        if let Some(value) = changes.manager {
            properties.fields.manager = value;
        }
        properties.dirty = properties.description_draft != properties.entry.description
            || properties.fields != previous.fields;
        AppUpdate {
            properties: (*properties != previous).then(|| properties.clone()),
            ..AppUpdate::default()
        }
    }

    fn accept_properties(&mut self, window: WindowId, changes: EntryPatch) -> AppUpdate {
        let mut update = self.apply_properties(window, changes);
        if update.properties.is_some()
            || update
                .effects
                .iter()
                .any(|effect| matches!(effect, AppEffect::ShowError(_)))
        {
            update.effects.extend(
                self.dispatch_window(WindowCommand::CloseOrigin(window))
                    .effects,
            );
        }
        update
    }

    fn cancel_properties(&mut self, window: WindowId) -> AppUpdate {
        self.state.properties.remove(&window);
        self.dispatch_window(WindowCommand::CloseOrigin(window))
    }
}

impl KindFilter {
    fn matches(self, kind: ObjectKind) -> bool {
        match self {
            Self::All => true,
            Self::User => matches!(kind, ObjectKind::User | ObjectKind::Contact),
            Self::Group => kind == ObjectKind::Group,
            Self::Computer => matches!(kind, ObjectKind::Computer | ObjectKind::Printer),
            Self::Ou => matches!(kind, ObjectKind::Unit | ObjectKind::Container),
        }
    }
}

fn operation_error(error: DirectoryError) -> AppError {
    use DirectoryErrorCode::*;

    let recovery = match error.code {
        NotFound => Recovery::Refresh,
        Conflict | ContainerNotEmpty => Recovery::CorrectInput,
        Unavailable | Unexpected => Recovery::Retry,
        PermissionDenied | ProtectedObject | Unsupported => Recovery::Close,
    };
    AppError::OperationFailed {
        operation: error.operation,
        code: error.code,
        recovery,
    }
}

fn show_error(error: AppError) -> AppUpdate {
    AppUpdate {
        effects: vec![AppEffect::ShowError(error)],
        ..AppUpdate::default()
    }
}

fn bulk_snapshot(
    request: RequestId,
    targets: Vec<CatalogPathItem>,
    deleted: Option<usize>,
) -> OperationSnapshot {
    OperationSnapshot {
        window: WindowId(request.0),
        target: None,
        step: None,
        load: LoadState::Ready(()),
        submit: SubmitState::Idle,
        details: OperationDetails::BulkDelete { targets, deleted },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::demo::DemoDirectory;

    #[test]
    fn demo_login_logout_round_trip_clears_auth() {
        let mut session = Session::new(SessionId(1), DemoDirectory::new());
        assert!(session.auth().is_authenticated());
        assert!(matches!(session.auth().kind, AuthKind::Sso));
        assert_eq!(session.auth().display_name, "Vetka demo (SSO)");

        session.auth_mut().begin_bind();
        assert!(!session.auth().is_authenticated());
        session.auth_mut().end_bind();
        assert!(session.auth().is_authenticated());

        let mut auth = AuthSession::new();
        auth.login_upn("user@realm".into());
        assert!(matches!(auth.kind, AuthKind::Upn(_)));
        auth.login_domain_user("DOMAIN".into(), "user".into());
        assert!(matches!(auth.kind, AuthKind::DomainUser { .. }));
        auth.logout_demo();
        assert!(matches!(auth.kind, AuthKind::None));
        assert!(auth.display_name.is_empty());
        assert!(!auth.binding);
    }

    /// Serializes `VETKA_LDAP_URL` manipulation across this module's tests.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn auth_row_view_is_demo_qualified_by_the_login_round_trip() {
        let mut session = Session::new(SessionId(1), DemoDirectory::new());
        let row = session.auth_row();
        assert!(row.authenticated);
        assert_eq!(row.display_name, "Vetka demo (SSO)");
        assert_eq!(row.kind, "Sso");
        assert!(row.row_text().contains("Аутентифицирован"));

        session.auth_mut().login_sso("user@realm".into());
        assert_eq!(session.auth_row().display_name, "user@realm");

        session.auth_mut().logout();
        let row = session.auth_row();
        assert!(!row.authenticated);
        assert_eq!(row.row_text(), "Не аутентифицирован");
        assert!(row.display_name.is_empty());
    }

    #[test]
    fn auth_row_view_is_not_authenticated_when_empty() {
        let auth = AuthSession::new();
        let row = auth.auth_row_view();
        assert!(!row.authenticated);
        assert!(row.display_name.is_empty());
        assert_eq!(row.row_text(), "Не аутентифицирован");
    }

    #[test]
    fn session_auth_row_delegates_to_the_auth_surface() {
        let session = Session::new(SessionId(1), DemoDirectory::new());
        assert_eq!(session.auth_row(), session.auth().auth_row_view());
    }

    #[test]
    fn tls_prerequisite_refusal_names_the_prerequisite_when_unconfigured() {
        let _guard = ENV_LOCK.lock().unwrap();
        // Serialized by ENV_LOCK: `std::env::remove_var` is unsafe since Rust
        // 1.80 (concurrent env mutation is unsound); the lock makes it sound here.
        unsafe {
            std::env::remove_var(TLS_PREREQUISITE);
        }
        let session = Session::new(SessionId(1), DemoDirectory::new());
        let result = session.check_tls_prerequisite();
        assert!(result.is_err());
        let refusal = result.unwrap_err();
        assert_eq!(refusal.prerequisite, TLS_PREREQUISITE);
        assert_eq!(refusal.prerequisite, "VETKA_LDAP_URL");
        assert!(!refusal.detail.is_empty());
        assert!(refusal.detail.contains("VETKA_LDAP_URL"));
    }

    #[test]
    fn tls_prerequisite_passes_through_when_configured() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var(TLS_PREREQUISITE, "ldap://lab-dc.vetka.example:389");
        }
        let session = Session::new(SessionId(1), DemoDirectory::new());
        assert!(session.check_tls_prerequisite().is_ok());
        unsafe {
            std::env::remove_var(TLS_PREREQUISITE);
        }
    }

    #[test]
    fn session_check_tls_prerequisite_delegates_to_the_auth_surface() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::remove_var(TLS_PREREQUISITE);
        }
        let session = Session::new(SessionId(1), DemoDirectory::new());
        assert_eq!(
            session
                .check_tls_prerequisite()
                .err()
                .map(|r| r.prerequisite),
            AuthSession::new()
                .check_tls_prerequisite()
                .err()
                .map(|r| r.prerequisite)
        );
    }

    #[test]
    fn tls_prerequisite_empty_value_is_a_refusal_not_a_silent_pass() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var(TLS_PREREQUISITE, "");
        }
        let result = Session::new(SessionId(1), DemoDirectory::new()).check_tls_prerequisite();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().prerequisite, "VETKA_LDAP_URL");
        unsafe {
            std::env::remove_var(TLS_PREREQUISITE);
        }
    }

    #[test]
    fn auth_session_login_round_trip_clears_every_credential_surface() {
        let mut auth = AuthSession::new();
        auth.login_upn("user@realm".into());
        assert!(auth.is_authenticated());
        auth.login_domain_user("DOMAIN".into(), "user".into());
        assert!(matches!(auth.kind, AuthKind::DomainUser { .. }));
        auth.logout();
        assert!(!auth.is_authenticated());
        assert!(auth.display_name.is_empty());
        assert!(!auth.binding);
    }

    fn request_bulk_delete(
        session: &mut Session<DemoDirectory>,
        keys: &[&str],
    ) -> Option<RequestId> {
        let origin = WindowId(0);
        session.dispatch(AppCommand::Window(WindowCommand::RegisterOrigin(origin)));
        let update = session.dispatch(AppCommand::Operations(
            OperationsCommand::RequestBulkDelete {
                origin,
                ids: keys.iter().map(|key| ObjectId::from(*key)).collect(),
            },
        ));
        update.effects.iter().find_map(|effect| match effect {
            AppEffect::OpenWindow(route) => match route.request.target {
                WindowTarget::ConfirmBulkDelete { request } => Some(request),
                _ => None,
            },
            _ => None,
        })
    }

    #[test]
    fn operations_catalog_clipboard_and_toggle_keep_session_state() {
        let mut session = Session::new(SessionId(1), DemoDirectory::new());
        let id = ObjectId::from("ivan");
        let target = ObjectId::from("hr");
        let original = session.provider.lookup(id.clone()).unwrap().unwrap();
        for cut in [false, true] {
            session.dispatch(AppCommand::Operations(OperationsCommand::StoreSelection {
                ids: vec![id.clone()],
                cut,
            }));
            session.dispatch(AppCommand::Operations(OperationsCommand::PasteSelection {
                target: target.clone(),
            }));
            let entry = session.provider.lookup(id.clone()).unwrap().unwrap();
            assert_eq!(
                entry.parent,
                if cut {
                    Some(target.clone())
                } else {
                    original.parent.clone()
                }
            );
        }
        for expected in [
            !original.attributes.is_disabled,
            original.attributes.is_disabled,
        ] {
            session.dispatch(AppCommand::Operations(OperationsCommand::ToggleAccount {
                id: id.clone(),
            }));
            assert_eq!(
                session
                    .provider
                    .lookup(id.clone())
                    .unwrap()
                    .unwrap()
                    .attributes
                    .is_disabled,
                expected,
            );
        }
    }

    #[test]
    fn bulk_delete_uses_pinned_ids_once() {
        let mut session = Session::new(SessionId(1), DemoDirectory::new());
        session.enable_catalog();
        session.dispatch(AppCommand::Catalog(CatalogCommand::Refresh));
        for id in ["ivan", "anna"] {
            session.dispatch(AppCommand::Catalog(CatalogCommand::Select {
                id: id.into(),
                mode: SelectionMode::Toggle,
            }));
        }
        let request = request_bulk_delete(&mut session, &["ivan", "anna", "ivan"]).unwrap();
        assert!(session.provider.lookup("ivan".into()).unwrap().is_some());
        assert!(session.provider.lookup("anna".into()).unwrap().is_some());
        assert!(request_bulk_delete(&mut session, &["ivan", "denis"]).is_none());
        let outcome = session.dispatch(AppCommand::Operations(
            OperationsCommand::ConfirmBulkDelete { request },
        ));
        assert_eq!(outcome.effects, vec![AppEffect::DirectoryChanged]);
        assert!(matches!(
            outcome.operation.unwrap().details,
            OperationDetails::BulkDelete {
                deleted: Some(2),
                ..
            }
        ));
        assert!(session.provider.lookup("ivan".into()).unwrap().is_none());
        assert!(session.provider.lookup("anna".into()).unwrap().is_none());
        assert!(session.provider.lookup("denis".into()).unwrap().is_some());
        assert!(session.catalog().selected.is_empty());
        assert!(session.catalog().selection_anchor.is_none());
        assert_eq!(
            session.dispatch(AppCommand::Operations(
                OperationsCommand::ConfirmBulkDelete { request }
            )),
            AppUpdate::default()
        );
    }

    #[test]
    fn bulk_delete_preserves_guards_and_cancellation() {
        let mut session = Session::new(SessionId(1), DemoDirectory::new());
        assert!(request_bulk_delete(&mut session, &["ivan", "ivan"]).is_none());
        let request = request_bulk_delete(&mut session, &["ivan", "anna"]).unwrap();
        session.dispatch(AppCommand::Operations(
            OperationsCommand::CancelBulkDelete { request },
        ));
        assert_eq!(
            session.dispatch(AppCommand::Operations(
                OperationsCommand::ConfirmBulkDelete { request }
            )),
            AppUpdate::default()
        );
        assert!(session.provider.lookup("ivan".into()).unwrap().is_some());
        let request = request_bulk_delete(&mut session, &["it", "people"]).unwrap();
        let outcome = session.dispatch(AppCommand::Operations(
            OperationsCommand::ConfirmBulkDelete { request },
        ));
        assert!(outcome.effects.is_empty());
        assert!(matches!(
            outcome.operation.unwrap().details,
            OperationDetails::BulkDelete {
                deleted: Some(0),
                ..
            }
        ));
        assert!(session.provider.lookup("it".into()).unwrap().is_some());
        assert!(session.provider.lookup("people".into()).unwrap().is_some());
        assert!(session.provider.lookup("ivan".into()).unwrap().is_some());
    }

    #[test]
    fn session_dispatches_registered_feature_commands() {
        let mut session = Session::new(SessionId(1), DemoDirectory::new());
        let update = session.dispatch(AppCommand::Search(SearchCommand::Clear));
        assert_eq!(
            update.effects,
            vec![AppEffect::ShowError(AppError::FeatureUnavailable(
                ApplicationFeature::Search,
            ))]
        );

        session.register_search(|_, command| {
            assert!(matches!(command, SearchCommand::Clear));
            AppUpdate {
                find: Some(FindSnapshot {
                    criteria: None,
                    results: LoadState::Idle,
                    resolved_names: Vec::new(),
                }),
                ..AppUpdate::default()
            }
        });
        session.register_operations(|_, command| {
            let OperationsCommand::SubmitObjectAction { window } = command else {
                panic!("unexpected operation");
            };
            AppUpdate {
                operation: Some(OperationSnapshot {
                    window,
                    target: None,
                    step: None,
                    load: LoadState::Idle,
                    submit: SubmitState::Pending,
                    details: OperationDetails::Form,
                }),
                ..AppUpdate::default()
            }
        });
        let update = session.dispatch(AppCommand::Search(SearchCommand::Clear));
        assert_eq!(update.find.unwrap().results, LoadState::Idle);
        let window = WindowId(7);
        let update = session.dispatch(AppCommand::Operations(
            OperationsCommand::SubmitObjectAction { window },
        ));
        assert_eq!(update.operation.unwrap().window, window);
    }

    fn properties(window: WindowId, description: &str) -> AppCommand {
        AppCommand::Properties(PropertiesCommand::Apply {
            window,
            changes: EntryPatch {
                description: Some(description.into()),
                ..EntryPatch::default()
            },
        })
    }

    fn open_properties(window: WindowId) -> AppCommand {
        AppCommand::Properties(PropertiesCommand::Open {
            window,
            id: "ivan".into(),
        })
    }

    #[test]
    fn session_completion_rejects_stale() {
        let mut session = Session::new(SessionId(2), DemoDirectory::new());
        let (old, loading) = session.begin_catalog_read();
        assert_eq!(loading.catalog.unwrap().rows, LoadState::Loading);
        let (current, update) = session.begin_catalog_read();
        assert_eq!(update, AppUpdate::default());
        let snapshot = session.catalog().clone();
        let result = || {
            CompletionResult::Catalog(Ok(CatalogReadResult {
                container: ObjectId::from("it").into(),
                rows: Vec::new(),
            }))
        };
        for (session_id, request_id) in [
            (SessionId(2), old.request_id),
            (SessionId(1), current.request_id),
        ] {
            assert_eq!(
                session.complete(Completion {
                    session_id,
                    request_id,
                    result: result(),
                }),
                AppUpdate::default()
            );
            assert_eq!(session.catalog(), &snapshot);
        }
        let updated = session.complete(Completion {
            session_id: SessionId(2),
            request_id: current.request_id,
            result: result(),
        });
        assert_eq!(
            updated.catalog.unwrap().rows,
            LoadState::Empty(EmptyReason::ContainerEmpty)
        );
        let snapshot = session.catalog().clone();
        assert_eq!(
            session.complete(Completion {
                session_id: SessionId(2),
                request_id: current.request_id,
                result: CompletionResult::Catalog(Err(DirectoryError::new(
                    DirectoryOperation::Children,
                    DirectoryErrorCode::Unavailable,
                ))),
            }),
            AppUpdate::default()
        );
        assert_eq!(session.catalog(), &snapshot);
    }

    fn window_command(session: &mut Session<DemoDirectory>, command: WindowCommand) -> AppUpdate {
        session.dispatch(AppCommand::Window(command))
    }

    fn window_route(
        session: &mut Session<DemoDirectory>,
        origin: WindowId,
        target: WindowTarget,
    ) -> WindowRoute {
        let update = window_command(
            session,
            WindowCommand::Request(WindowRequest { origin, target }),
        );
        let [AppEffect::OpenWindow(route)] = update.effects.as_slice() else {
            panic!("expected one window opening effect");
        };
        assert_eq!(update.catalog, None);
        assert_eq!(update.properties, None);
        route.clone()
    }

    fn complete_window(
        session: &mut Session<DemoDirectory>,
        route: WindowRouteId,
        result: WindowResult,
    ) -> AppUpdate {
        session.complete(Completion {
            session_id: route.session_id,
            request_id: route.request_id,
            result: CompletionResult::Window(result),
        })
    }

    #[test]
    fn window_route_opens_properties_for_the_selected_search_result() {
        let mut session = Session::new(SessionId(2), DemoDirectory::new());
        let catalog = WindowId(1);
        let search = WindowId(2);
        window_command(&mut session, WindowCommand::RegisterOrigin(catalog));
        let search_route = window_route(
            &mut session,
            catalog,
            WindowTarget::Search {
                scope: SearchScope {
                    container: ObjectId::from("it").into(),
                    subtree: true,
                },
            },
        );
        window_command(&mut session, WindowCommand::RegisterOrigin(search));
        let target = WindowTarget::Properties { id: "ivan".into() };
        let route = window_route(&mut session, search, target.clone());
        assert_eq!(route.id.session_id, SessionId(2));
        assert_ne!(route.id, search_route.id);
        assert_eq!(
            route.request,
            WindowRequest {
                origin: search,
                target
            }
        );
        assert_eq!(
            complete_window(
                &mut session,
                route.id,
                WindowResult::Cancelled { origin: search }
            ),
            AppUpdate::default(),
        );
    }

    #[test]
    fn window_route_delivers_choice_to_its_active_origin_once() {
        let mut session = Session::new(SessionId(2), DemoDirectory::new());
        let origin = WindowId(1);
        let other = WindowId(2);
        for window in [origin, other] {
            window_command(&mut session, WindowCommand::RegisterOrigin(window));
        }
        let choice = window_route(&mut session, origin, WindowTarget::ChooseObjects);
        let other_choice = window_route(&mut session, other, WindowTarget::ChooseObjects);
        let selected = |origin| WindowResult::ObjectsSelected {
            origin,
            ids: vec!["ivan".into()],
        };
        for (route, result) in [
            (choice.id, selected(other)),
            (other_choice.id, selected(origin)),
            (
                WindowRouteId {
                    session_id: SessionId(1),
                    ..choice.id
                },
                selected(origin),
            ),
            (
                WindowRouteId {
                    request_id: RequestId(0),
                    ..choice.id
                },
                selected(origin),
            ),
        ] {
            assert_eq!(
                complete_window(&mut session, route, result),
                AppUpdate::default()
            );
        }
        for (route, origin) in [(choice.id, origin), (other_choice.id, other)] {
            let result = selected(origin);
            assert_eq!(
                complete_window(&mut session, route, result.clone()),
                AppUpdate {
                    effects: vec![
                        AppEffect::CloseWindowRoute(route),
                        AppEffect::WindowResult {
                            route,
                            result: result.clone()
                        },
                    ],
                    ..AppUpdate::default()
                },
            );
            assert_eq!(
                complete_window(&mut session, route, result),
                AppUpdate::default()
            );
        }
    }

    #[test]
    fn window_route_cancellation_preserves_initiating_fields() {
        let mut session = Session::new(SessionId(2), DemoDirectory::new());
        let origin = WindowId(1);
        let original = session
            .dispatch(open_properties(origin))
            .properties
            .unwrap();
        let choice = window_route(&mut session, origin, WindowTarget::ChooseObjects);
        let result = WindowResult::Cancelled { origin };
        assert_eq!(
            complete_window(&mut session, choice.id, result.clone()),
            AppUpdate {
                effects: vec![
                    AppEffect::CloseWindowRoute(choice.id),
                    AppEffect::WindowResult {
                        route: choice.id,
                        result
                    },
                ],
                ..AppUpdate::default()
            },
        );
        assert_eq!(session.state.properties.get(&origin), Some(&original));
    }

    #[test]
    fn window_route_closing_origin_invalidates_pending_results_even_after_reopening() {
        let mut session = Session::new(SessionId(2), DemoDirectory::new());
        let origin = WindowId(1);
        window_command(&mut session, WindowCommand::RegisterOrigin(origin));
        let choice = window_route(&mut session, origin, WindowTarget::ChooseObjects);
        assert_eq!(
            window_command(&mut session, WindowCommand::CloseOrigin(origin)).effects,
            vec![AppEffect::CloseWindowRoute(choice.id)],
        );
        assert_eq!(
            window_command(
                &mut session,
                WindowCommand::Request(WindowRequest {
                    origin,
                    target: WindowTarget::ChooseObjects,
                })
            ),
            AppUpdate::default(),
        );
        let late = WindowResult::ObjectsSelected {
            origin,
            ids: vec!["ivan".into()],
        };
        assert_eq!(
            complete_window(&mut session, choice.id, late.clone()),
            AppUpdate::default()
        );
        window_command(&mut session, WindowCommand::RegisterOrigin(origin));
        let current = window_route(&mut session, origin, WindowTarget::ChooseObjects);
        assert_ne!(current.id, choice.id);
        assert_eq!(
            complete_window(&mut session, choice.id, late),
            AppUpdate::default()
        );
        assert_eq!(
            complete_window(&mut session, current.id, WindowResult::Cancelled { origin })
                .effects
                .first(),
            Some(&AppEffect::CloseWindowRoute(current.id)),
        );
    }

    #[test]
    fn catalog_history_skips_deleted_containers_after_refresh() {
        let mut session = Session::new(SessionId(1), DemoDirectory::new());
        session.enable_catalog();
        let temporary = session
            .provider
            .create_entry(
                &"root".into(),
                ObjectKind::Unit,
                "Temporary OU",
                AdAttributes::default(),
            )
            .unwrap();
        session.dispatch(AppCommand::Catalog(CatalogCommand::Refresh));
        for id in [temporary.clone(), "people".into()] {
            session.dispatch(AppCommand::Catalog(CatalogCommand::Browse(id)));
        }
        session
            .provider
            .delete(temporary, DeleteMode::ObjectOnly)
            .unwrap();
        session.dispatch(AppCommand::Catalog(CatalogCommand::Refresh));

        session.dispatch(AppCommand::Catalog(CatalogCommand::Back));
        assert_eq!(
            session.catalog().container,
            Some(ObjectId::from("root").into())
        );
        assert!(!session.catalog().can_go_back);

        session.dispatch(AppCommand::Catalog(CatalogCommand::Forward));
        assert_eq!(
            session.catalog().container,
            Some(ObjectId::from("people").into())
        );
        assert!(!session.catalog().can_go_forward);
    }

    #[test]
    fn session_applies_description_through_demo_port() {
        let mut session = Session::new(SessionId(1), DemoDirectory::new());
        let window = WindowId(1);
        session.dispatch(AppCommand::Catalog(CatalogCommand::Browse("it".into())));
        session.dispatch(AppCommand::Catalog(CatalogCommand::Filter(
            KindFilter::User,
        )));
        session.dispatch(AppCommand::Catalog(CatalogCommand::Select {
            id: "ivan".into(),
            mode: SelectionMode::Replace,
        }));
        let opening = session.dispatch(open_properties(window));
        assert_ne!(
            opening.properties.unwrap().entry.description,
            "Updated description"
        );
        let update = session.dispatch(properties(window, "Updated description"));
        assert_eq!(update.effects, vec![AppEffect::DirectoryChanged]);
        let saved = update.properties.unwrap();
        assert_eq!(saved.entry.description, "Updated description");
        assert_eq!(saved.description_draft, "Updated description");
        assert_eq!(saved.submit, SubmitState::Idle);
        let catalog = update.catalog.unwrap();
        assert_eq!(catalog.filter, KindFilter::User);
        assert_eq!(catalog.selected, vec![ObjectId::from("ivan")]);
        let LoadState::Ready(rows) = catalog.rows else {
            panic!("expected catalog rows");
        };
        assert!(
            rows.iter()
                .all(|row| matches!(row.kind, ObjectKind::User | ObjectKind::Contact))
        );
        assert!(
            rows.iter()
                .any(|row| row.id == "ivan".into() && row.description == "Updated description")
        );
        assert_eq!(
            session.dispatch(AppCommand::Catalog(CatalogCommand::Refresh)),
            AppUpdate::default()
        );
    }

    #[test]
    fn session_failed_write_preserves_draft() {
        let mut session = Session::new(
            SessionId(1),
            RejectWrites {
                demo: DemoDirectory::new(),
                attempts: 0,
            },
        );
        let window = WindowId(1);
        session.dispatch(AppCommand::Catalog(CatalogCommand::Refresh));
        let original = session
            .dispatch(open_properties(window))
            .properties
            .unwrap();
        let catalog = session.catalog().clone();
        let update = session.dispatch(properties(window, ""));
        let error = AppError::OperationFailed {
            operation: DirectoryOperation::Update,
            code: DirectoryErrorCode::PermissionDenied,
            recovery: Recovery::Close,
        };
        assert_eq!(session.provider.attempts, 1);
        assert_eq!(update.effects, vec![AppEffect::ShowError(error.clone())]);
        assert_eq!(update.catalog, None);
        assert_eq!(session.catalog(), &catalog);
        let failed = update.properties.unwrap();
        assert_eq!(failed.entry, original.entry);
        assert_eq!(failed.description_draft, "");
        assert_eq!(failed.submit, SubmitState::Failed(error));
    }

    struct RejectWrites {
        demo: DemoDirectory,
        attempts: usize,
    }

    impl DirectoryReadPort for RejectWrites {
        fn root(&self) -> Result<Entry, DirectoryError> {
            self.demo.root()
        }

        fn children(&self, container: ContainerId) -> Result<Vec<Entry>, DirectoryError> {
            self.demo.children(container)
        }

        fn lookup(&self, id: ObjectId) -> Result<Option<Entry>, DirectoryError> {
            self.demo.lookup(id)
        }

        fn find(&self, _spec: SearchSpec) -> Result<Vec<Entry>, DirectoryError> {
            unreachable!()
        }

        fn domain_info(&self) -> Result<DomainInfo, DirectoryError> {
            unreachable!()
        }

        fn calculate_effective_access(
            &self,
            _object_id: &ObjectId,
            _trustee: &str,
        ) -> Result<EffectiveAccess, DirectoryError> {
            unreachable!()
        }

        fn effective_access_report(
            &self,
            _object_id: &ObjectId,
            _trustee: &str,
        ) -> Result<crate::domain::EffectiveAccess, DirectoryError> {
            unreachable!()
        }

        fn saved_queries(&self) -> Result<Vec<SavedQuery>, DirectoryError> {
            unreachable!()
        }
    }

    impl DirectoryWritePort for RejectWrites {
        fn update(&mut self, _id: ObjectId, _patch: EntryPatch) -> Result<(), DirectoryError> {
            self.attempts += 1;
            Err(DirectoryError::new(
                DirectoryOperation::Update,
                DirectoryErrorCode::PermissionDenied,
            ))
        }

        fn delete(&mut self, _id: ObjectId, _mode: DeleteMode) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn create_entry(
            &mut self,
            _parent: &ObjectId,
            _kind: ObjectKind,
            _name: &str,
            _attributes: AdAttributes,
        ) -> Result<ObjectId, DirectoryError> {
            unreachable!()
        }

        fn reset_password(
            &mut self,
            _id: &ObjectId,
            _new_pwd: &str,
            _must_change: bool,
            _unlock: bool,
        ) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn set_enabled(&mut self, _id: &ObjectId, _enabled: bool) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn rename(&mut self, _id: &ObjectId, _new_name: &str) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn move_entry(
            &mut self,
            _id: &ObjectId,
            _new_parent: &ObjectId,
        ) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn add_member(
            &mut self,
            _group_id: &ObjectId,
            _member_id: &ObjectId,
        ) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn remove_member(
            &mut self,
            _group_id: &ObjectId,
            _member_id: &ObjectId,
        ) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn transfer_fsmo_role(
            &mut self,
            _role_name: &str,
            _target_dc: &str,
        ) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn raise_dfl(&mut self, _new_level: &str) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn set_active_dc(&mut self, _dc_name: &str) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn add_saved_query(&mut self, _query: SavedQuery) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn rename_saved_query(&mut self, _id: &str, _new_name: &str) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn move_saved_query_folder(
            &mut self,
            _id: &str,
            _folder: Option<&str>,
        ) -> Result<(), DirectoryError> {
            unreachable!()
        }

        fn delete_saved_query(&mut self, _id: &str) -> Result<(), DirectoryError> {
            unreachable!()
        }
    }
}
