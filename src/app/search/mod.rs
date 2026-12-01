#![allow(dead_code)]
mod resolve;

use std::collections::{HashMap, HashSet};

use super::contracts::{
    AppError, CatalogRow, DirectoryError, DirectoryErrorCode, Entry, FindSnapshot, LoadState,
    ObjectAction, ObjectId, ObjectKind, Recovery, SearchCommand, SearchKind, SearchScope,
    SearchSpec, ValidationField, ValidationReason, WindowId, WindowRequest, WindowResult,
    WindowTarget,
};
use super::ports::DirectoryReadPort;

pub(crate) struct SearchState {
    origin: WindowId,
    snapshot: FindSnapshot,
    parents: HashMap<ObjectId, String>,
    display_names: HashMap<ObjectId, String>,
    resolution: LoadState<()>,
    filter_text: String,
    filter_validation_error: String,
}

impl SearchState {
    pub(crate) fn new(origin: WindowId) -> Self {
        Self {
            origin,
            snapshot: FindSnapshot {
                criteria: None,
                results: LoadState::Idle,
                resolved_names: Vec::new(),
            },
            parents: HashMap::new(),
            display_names: HashMap::new(),
            resolution: LoadState::Idle,
            filter_text: String::new(),
            filter_validation_error: String::new(),
        }
    }

    pub(crate) fn filter_text(&self) -> &str {
        &self.filter_text
    }

    pub(crate) fn filter_validation_error(&self) -> &str {
        &self.filter_validation_error
    }

    pub(crate) fn set_filter_text(&mut self, text: String) {
        self.filter_text = text;
    }

    pub(crate) fn validate_filter(&mut self) {
        self.filter_validation_error = match crate::domain::validate_ldap_filter(&self.filter_text)
        {
            Ok(()) => String::new(),
            Err(msg) => msg,
        };
    }

    pub(crate) fn snapshot(&self) -> &FindSnapshot {
        &self.snapshot
    }

    pub(crate) fn resolution(&self) -> &LoadState<()> {
        &self.resolution
    }

    pub(crate) fn parent_name(&self, id: &ObjectId) -> Option<&str> {
        self.parents.get(id).map(String::as_str)
    }

    pub(crate) fn display_name(&self, id: &ObjectId) -> Option<&str> {
        self.display_names.get(id).map(String::as_str)
    }

    pub(crate) fn clear_resolution(&mut self) {
        self.snapshot.resolved_names.clear();
        self.display_names.clear();
        self.resolution = LoadState::Idle;
    }

    pub(crate) fn dispatch(
        &mut self,
        provider: &impl DirectoryReadPort,
        command: SearchCommand,
    ) -> Result<Option<WindowResult>, AppError> {
        match command {
            SearchCommand::Run(spec) => {
                self.run(provider, spec);
                Ok(None)
            }
            SearchCommand::Clear => {
                self.snapshot.criteria = None;
                self.snapshot.results = LoadState::Idle;
                self.parents.clear();
                Ok(None)
            }
            SearchCommand::ResolveNames { origin, input } if origin == self.origin => {
                self.resolve(provider, &input);
                Ok(None)
            }
            SearchCommand::AcceptResolved { origin } if origin == self.origin => {
                let ids: Vec<_> = self
                    .snapshot
                    .resolved_names
                    .iter()
                    .filter_map(|name| name.object.as_ref().map(|row| row.id.clone()))
                    .collect();
                if ids.is_empty() {
                    return Err(AppError::Validation {
                        field: ValidationField::Target,
                        reason: ValidationReason::Required,
                    });
                }
                self.clear_resolution();
                Ok(Some(WindowResult::ObjectsSelected { origin, ids }))
            }
            _ => Ok(None),
        }
    }

    pub(crate) fn request_for_result(
        &self,
        id: ObjectId,
        action: Option<ObjectAction>,
    ) -> Option<WindowRequest> {
        if !matches!(&self.snapshot.results, LoadState::Ready(rows) if rows.iter().any(|row| row.id == id))
        {
            return None;
        }
        Some(WindowRequest {
            origin: self.origin,
            target: match action {
                Some(action) => WindowTarget::ObjectAction { id, action },
                None => WindowTarget::Properties { id },
            },
        })
    }

    pub(crate) fn spec_for_form(
        provider: &impl DirectoryReadPort,
        type_index: i32,
        use_ldap: bool,
        name: &str,
        description: &str,
        expression: &str,
    ) -> Result<SearchSpec, AppError> {
        let scope = SearchScope {
            container: provider.root().map_err(search_error)?.id.into(),
            subtree: true,
        };
        if use_ldap
            || type_index == 4
            || (!expression.trim().is_empty()
                && name.trim().is_empty()
                && description.trim().is_empty())
        {
            let expression = expression.trim();
            return Ok(SearchSpec::Ldap {
                scope,
                expression: if expression.is_empty() {
                    "(objectClass=*)"
                } else {
                    expression
                }
                .into(),
            });
        }
        let kind = match type_index {
            0 => SearchKind::UsersContactsAndGroups,
            1 => SearchKind::Computers,
            2 => SearchKind::SharedFolders,
            3 => SearchKind::Printers,
            _ => SearchKind::Any,
        };
        Ok(SearchSpec::Criteria {
            scope,
            kind,
            name: name.into(),
            description: description.into(),
        })
    }

    fn run(&mut self, provider: &impl DirectoryReadPort, spec: SearchSpec) {
        self.parents.clear();
        self.snapshot.criteria = Some(spec.clone());
        self.snapshot.results = LoadState::Loading;
        self.snapshot.results = match provider.find(spec) {
            Ok(entries) if entries.is_empty() => {
                LoadState::Empty(super::contracts::EmptyReason::SearchNoMatches)
            }
            Ok(entries) => {
                let mut container_names = HashMap::new();
                for entry in &entries {
                    if let Some(parent) = &entry.parent {
                        let name = container_names.entry(parent.clone()).or_insert_with(|| {
                            provider
                                .lookup(parent.clone())
                                .ok()
                                .flatten()
                                .map(|entry| entry.name)
                        });
                        if let Some(name) = name {
                            self.parents.insert(entry.id.clone(), name.clone());
                        }
                    }
                }
                LoadState::Ready(entries.into_iter().map(CatalogRow::from).collect())
            }
            Err(error) => LoadState::Failed(search_error(error)),
        };
    }
}

pub(crate) fn validate_ldap_filter_text(text: &str) -> Result<(), String> {
    crate::domain::validate_ldap_filter(text)
}

pub(crate) fn search_error(error: DirectoryError) -> AppError {
    AppError::OperationFailed {
        operation: error.operation,
        code: error.code,
        recovery: match error.code {
            DirectoryErrorCode::PermissionDenied | DirectoryErrorCode::Unsupported => {
                Recovery::Close
            }
            DirectoryErrorCode::NotFound => Recovery::Refresh,
            _ => Recovery::Retry,
        },
    }
}

pub(crate) fn find_criteria(
    provider: &(impl DirectoryReadPort + ?Sized),
    scope: SearchScope,
    kind: SearchKind,
    name: &str,
    description: &str,
) -> Result<Vec<Entry>, DirectoryError> {
    let name = name.trim().to_lowercase();
    let description = description.trim().to_lowercase();
    let name = name.trim_matches('*');
    let description = description.trim_matches('*');

    let mut pending = provider.children(scope.container.clone())?;
    let mut visited = HashSet::from([scope.container.0]);
    let mut entries = Vec::new();
    pending.reverse();
    while let Some(entry) = pending.pop() {
        if scope.subtree {
            if !visited.insert(entry.id.clone()) {
                continue;
            }
            if entry.kind.is_container() {
                pending.extend(
                    provider
                        .children(entry.id.clone().into())?
                        .into_iter()
                        .rev(),
                );
            }
        }

        let matches_kind = match kind {
            SearchKind::Any => true,
            SearchKind::UsersContactsAndGroups => matches!(
                entry.kind,
                ObjectKind::User | ObjectKind::Contact | ObjectKind::Group
            ),
            SearchKind::Computers => entry.kind == ObjectKind::Computer,
            SearchKind::SharedFolders => entry.kind == ObjectKind::SharedFolder,
            SearchKind::Printers => entry.kind == ObjectKind::Printer,
        };
        if matches_kind
            && (name.is_empty()
                || entry.name.to_lowercase().contains(name)
                || entry
                    .attributes
                    .sam_account_name
                    .to_lowercase()
                    .contains(name)
                || entry.attributes.display_name.to_lowercase().contains(name))
            && (description.is_empty() || entry.description.to_lowercase().contains(description))
        {
            entries.push(entry);
        }
    }

    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::demo::DemoDirectory;

    #[test]
    fn search_ldap_filter_validation_keeps_text_and_exposes_error() {
        let provider = DemoDirectory::new();
        let origin = WindowId(7);
        let mut state = SearchState::new(origin);
        state.set_filter_text("(objectClass=user".to_string());
        state.validate_filter();
        assert!(!state.filter_validation_error().is_empty());
        assert_eq!(state.filter_text(), "(objectClass=user");
        state.set_filter_text("(objectClass=*)".to_string());
        state.validate_filter();
        assert!(state.filter_validation_error().is_empty());
    }

    #[test]
    fn search_scenario_distinguishes_first_launch_and_zero_matches() {
        let provider = DemoDirectory::new();
        let mut state = SearchState::new(WindowId(7));
        assert_eq!(state.snapshot().results, LoadState::Idle);
        let spec =
            SearchState::spec_for_form(&provider, 0, false, "несуществующее имя", "", "").unwrap();
        state.dispatch(&provider, SearchCommand::Run(spec)).unwrap();
        assert_eq!(
            state.snapshot().results,
            LoadState::Empty(super::super::contracts::EmptyReason::SearchNoMatches),
        );
        state.dispatch(&provider, SearchCommand::Clear).unwrap();
        assert_eq!(state.snapshot().results, LoadState::Idle);
    }

    #[test]
    fn search_scenario_uses_criteria_and_ldap_and_routes_matching_rows() {
        let provider = DemoDirectory::new();
        let origin = WindowId(7);
        let mut state = SearchState::new(origin);
        for (ldap, name, expression) in [
            (false, "Орлов", ""),
            (true, "несуществующее имя", "(sAMAccountName=iorlov)"),
        ] {
            let spec =
                SearchState::spec_for_form(&provider, 0, ldap, name, "", expression).unwrap();
            state.dispatch(&provider, SearchCommand::Run(spec)).unwrap();
            let LoadState::Ready(rows) = &state.snapshot().results else {
                panic!("search should find at least one object");
            };
            let id = rows
                .iter()
                .find(|row| row.name.contains("Орлов"))
                .unwrap()
                .id
                .clone();
            assert_eq!(
                state.request_for_result(id.clone(), Some(ObjectAction::Move)),
                Some(WindowRequest {
                    origin,
                    target: WindowTarget::ObjectAction {
                        id,
                        action: ObjectAction::Move
                    }
                }),
            );
            assert!(state.request_for_result("missing".into(), None).is_none());
        }
    }

    #[test]
    fn search_scenario_partial_selection_returns_once_to_its_origin() {
        let provider = DemoDirectory::new();
        let origin = WindowId(7);
        let mut state = SearchState::new(origin);
        state
            .dispatch(
                &provider,
                SearchCommand::ResolveNames {
                    origin,
                    input: "iorlov; admins; missing-user".into(),
                },
            )
            .unwrap();
        assert_eq!(
            state
                .snapshot()
                .resolved_names
                .iter()
                .map(|row| row.object.is_some())
                .collect::<Vec<_>>(),
            [true, true, false]
        );
        assert_eq!(
            state.dispatch(
                &provider,
                SearchCommand::AcceptResolved {
                    origin: WindowId(8)
                }
            ),
            Ok(None),
        );
        let Some(WindowResult::ObjectsSelected {
            origin: result_origin,
            ids,
        }) = state
            .dispatch(&provider, SearchCommand::AcceptResolved { origin })
            .unwrap()
        else {
            panic!("expected selected objects");
        };
        assert_eq!(result_origin, origin);
        assert_eq!(ids, [ObjectId::from("ivan"), ObjectId::from("admins")]);
        assert!(
            state
                .dispatch(&provider, SearchCommand::AcceptResolved { origin })
                .is_err()
        );
    }
}
