use std::collections::{HashMap, HashSet};

use crate::app::contracts::{
    AppError, CatalogBranch, CatalogCommand, CatalogPathItem, CatalogRow, CatalogSnapshot,
    DirectoryError, EmptyReason, Entry, KindFilter, LoadState, ObjectId, ObjectKind, Recovery,
    SearchScope, SearchSpec, SelectionMode, SortKey,
};
use crate::app::ports::DirectoryReadPort;
use crate::domain::DomainInfo;

const SAVED_QUERIES: &str = "saved_queries";
const GLOBAL_CATALOG: &str = "global_catalog";

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum CatalogAction {
    None,
    DeleteRequested(Vec<ObjectId>),
}

struct Branch {
    path_item: CatalogPathItem,
    parent: Option<ObjectId>,
    children: Vec<ObjectId>,
}

pub(crate) struct CatalogState {
    snapshot: CatalogSnapshot,
    back_history: Vec<ObjectId>,
    forward_history: Vec<ObjectId>,
    root: Option<ObjectId>,
    branches: HashMap<ObjectId, Branch>,
    expanded: HashSet<ObjectId>,
    advanced: bool,
}

impl CatalogState {
    pub(crate) fn new() -> Self {
        Self {
            snapshot: CatalogSnapshot {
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
            back_history: Vec::new(),
            forward_history: Vec::new(),
            root: None,
            branches: HashMap::new(),
            expanded: HashSet::new(),
            advanced: false,
        }
    }

    pub(crate) fn snapshot(&self) -> &CatalogSnapshot {
        &self.snapshot
    }

    pub(crate) fn dispatch(
        &mut self,
        provider: &impl DirectoryReadPort,
        command: CatalogCommand,
    ) -> CatalogAction {
        match command {
            CatalogCommand::RequestDeleteSelection => {
                if self.snapshot.selected.is_empty() {
                    return CatalogAction::None;
                }
                return CatalogAction::DeleteRequested(self.snapshot.selected.clone());
            }
            CatalogCommand::Refresh => {
                if let Err(error) = self.reload_tree(provider) {
                    self.snapshot.rows = LoadState::Failed(app_error(error));
                    return CatalogAction::None;
                }
                self.discard_missing_selection(provider);
                self.rebuild_rows(provider);
            }
            CatalogCommand::Browse(id) => {
                if self.branches.contains_key(&id) {
                    if let Some(current) = &self.snapshot.container
                        && current.0 != id
                    {
                        self.back_history.push(current.0.clone());
                        self.forward_history.clear();
                    }
                    self.open_container(provider, id);
                }
            }
            CatalogCommand::Back => {
                if let Some(id) = self.back_history.pop() {
                    if let Some(current) = &self.snapshot.container {
                        self.forward_history.push(current.0.clone());
                    }
                    self.open_container(provider, id);
                }
            }
            CatalogCommand::Forward => {
                if let Some(id) = self.forward_history.pop() {
                    if let Some(current) = &self.snapshot.container {
                        self.back_history.push(current.0.clone());
                    }
                    self.open_container(provider, id);
                }
            }
            CatalogCommand::Filter(filter) => {
                self.snapshot.filter = filter;
                self.rebuild_rows(provider);
            }
            CatalogCommand::Search(query) => {
                self.snapshot.query = query.trim_start().to_owned();
                self.rebuild_rows(provider);
            }
            CatalogCommand::Sort(sort) => {
                self.snapshot.ascending = self.snapshot.sort != sort || !self.snapshot.ascending;
                self.snapshot.sort = sort;
                self.rebuild_rows(provider);
            }
            CatalogCommand::Select { id, mode } => self.select(id, mode),
            CatalogCommand::ClearSelection => self.clear_selection(),
            CatalogCommand::SetAdvanced(enabled) => self.set_advanced(provider, enabled),
            CatalogCommand::ToggleBranch(id) => self.toggle_branch(&id),
        }
        self.snapshot.can_go_back = !self.back_history.is_empty();
        self.snapshot.can_go_forward = !self.forward_history.is_empty();
        CatalogAction::None
    }

    fn open_container(&mut self, provider: &impl DirectoryReadPort, id: ObjectId) {
        self.snapshot.container = Some(id.clone().into());
        self.snapshot.query.clear();
        self.clear_selection();
        self.update_path(id);
        self.rebuild_rows(provider);
    }

    fn set_advanced(&mut self, provider: &impl DirectoryReadPort, enabled: bool) {
        self.advanced = enabled;
        self.project_tree();
        self.rebuild_rows(provider);
    }

    fn toggle_branch(&mut self, id: &ObjectId) {
        if self
            .branches
            .get(id)
            .is_some_and(|branch| !branch.children.is_empty())
        {
            if !self.expanded.remove(id) {
                self.expanded.insert(id.clone());
            }
            self.project_tree();
        }
    }

    fn reload_tree(&mut self, provider: &impl DirectoryReadPort) -> Result<(), DirectoryError> {
        let root = provider.root()?;
        let root_id = root.id.clone();
        let mut branches = HashMap::new();
        let mut counts = [0; 3];
        let mut pending = vec![root];
        while let Some(entry) = pending.pop() {
            if branches.contains_key(&entry.id) {
                continue;
            }
            let mut children = Vec::new();
            for child in provider.children(entry.id.clone().into())? {
                match child.kind {
                    ObjectKind::User | ObjectKind::Contact => counts[0] += 1,
                    ObjectKind::Group => counts[1] += 1,
                    ObjectKind::Computer | ObjectKind::Printer => counts[2] += 1,
                    kind if kind.is_container() => {
                        children.push(child.id.clone());
                        pending.push(child);
                    }
                    _ => {}
                }
            }
            branches.insert(entry.id.clone(), branch(entry, children));
        }
        let saved_id = ObjectId::from(SAVED_QUERIES);
        branches
            .get_mut(&root_id)
            .unwrap()
            .children
            .insert(0, saved_id.clone());
        branches.insert(
            saved_id.clone(),
            Branch {
                path_item: CatalogPathItem {
                    id: saved_id,
                    name: "Сохраненные запросы".into(),
                },
                parent: Some(root_id.clone()),
                children: Vec::new(),
            },
        );
        if self.domain_info(provider).is_gc {
            let gc_id = ObjectId::from(GLOBAL_CATALOG);
            branches
                .get_mut(&root_id)
                .unwrap()
                .children
                .insert(0, gc_id.clone());
            branches.insert(
                gc_id.clone(),
                Branch {
                    path_item: CatalogPathItem {
                        id: gc_id,
                        name: "Global Catalog".into(),
                    },
                    parent: Some(root_id.clone()),
                    children: Vec::new(),
                },
            );
        }
        self.root = Some(root_id.clone());
        self.branches = branches;
        self.snapshot.counts = counts;
        self.expanded.retain(|id| self.branches.contains_key(id));
        let current = self
            .snapshot
            .container
            .as_ref()
            .map(|id| &id.0)
            .filter(|id| self.branches.contains_key(*id))
            .cloned()
            .unwrap_or(root_id);
        for history in [&mut self.back_history, &mut self.forward_history] {
            history.retain(|id| self.branches.contains_key(id));
            history.dedup();
            if history.last() == Some(&current) {
                history.pop();
            }
        }
        self.snapshot.container = Some(current.clone().into());
        self.update_path(current);
        Ok(())
    }

    fn update_path(&mut self, current: ObjectId) {
        let mut path = Vec::new();
        let mut visited = HashSet::new();
        let mut next = Some(current);
        while let Some(id) = next.take() {
            if !visited.insert(id.clone()) {
                break;
            }
            let Some(branch) = self.branches.get(&id) else {
                break;
            };
            if !branch.children.is_empty() {
                self.expanded.insert(id);
            }
            path.push(branch.path_item.clone());
            next = branch.parent.clone();
        }
        path.reverse();
        self.snapshot.path = path;
        self.project_tree();
    }

    fn project_tree(&mut self) {
        let mut rows = Vec::new();
        let mut pending: Vec<_> = self.root.iter().map(|id| (id, 0)).collect();
        let mut visited = HashSet::new();
        while let Some((id, depth)) = pending.pop() {
            if !visited.insert(id) || !self.visible_container(id) {
                continue;
            }
            let branch = &self.branches[id];
            let expanded = self.expanded.contains(id);
            rows.push(CatalogBranch {
                container: branch.path_item.clone(),
                depth,
                expanded,
                expandable: !branch.children.is_empty(),
            });
            if expanded {
                pending.extend(branch.children.iter().rev().map(|child| (child, depth + 1)));
            }
        }
        self.snapshot.tree = rows;
    }

    fn domain_info(&self, provider: &impl DirectoryReadPort) -> DomainInfo {
        provider.domain_info().unwrap_or_default()
    }

    fn visible_container(&self, id: &ObjectId) -> bool {
        self.advanced || !matches!(id.as_str(), "system" | "lost_and_found")
    }

    fn rebuild_rows(&mut self, provider: &impl DirectoryReadPort) {
        let Some(container) = self.snapshot.container.clone() else {
            return;
        };
        let searching = !self.snapshot.query.trim().is_empty();
        let result = if container.0.as_str() == GLOBAL_CATALOG {
            let scope = SearchScope {
                container: ObjectId::from("root").into(),
                subtree: true,
            };
            provider
                .find(SearchSpec::Ldap {
                    scope,
                    expression: "(objectClass=*)".into(),
                })
                .map(|entries| {
                    entries
                        .into_iter()
                        .map(CatalogRow::from)
                        .collect::<Vec<_>>()
                })
        } else if container.0.as_str() == SAVED_QUERIES {
            provider.saved_queries().map(|queries| {
                queries
                    .into_iter()
                    .map(|query| CatalogRow {
                        id: query.id.into(),
                        name: query.name,
                        kind: ObjectKind::Container,
                        description: query.ldap_filter,
                    })
                    .collect()
            })
        } else {
            let entries = if searching {
                provider.find(SearchSpec::Quick {
                    query: self.snapshot.query.clone(),
                })
            } else {
                provider.children(container.clone())
            };
            entries.map(|entries| {
                entries
                    .into_iter()
                    .filter(|entry| {
                        searching
                            || Some(&container.0) != self.root.as_ref()
                            || self.visible_container(&entry.id)
                    })
                    .map(CatalogRow::from)
                    .collect::<Vec<_>>()
            })
        };
        let mut rows = match result {
            Ok(rows) => rows,
            Err(error) => {
                self.snapshot.rows = LoadState::Failed(app_error(error));
                return;
            }
        };
        let had_rows = !rows.is_empty();
        rows.retain(|row| matches_filter(self.snapshot.filter, row.kind));
        let key = self.snapshot.sort;
        let ascending = self.snapshot.ascending;
        if ascending {
            rows.sort_by_cached_key(|row| sort_value(key, row));
        } else {
            rows.sort_by_cached_key(|row| std::cmp::Reverse(sort_value(key, row)));
        }
        self.snapshot.rows = if rows.is_empty() {
            LoadState::Empty(if had_rows {
                EmptyReason::FilterNoMatches
            } else if searching {
                EmptyReason::SearchNoMatches
            } else {
                EmptyReason::ContainerEmpty
            })
        } else {
            LoadState::Ready(rows)
        };
    }

    fn clear_selection(&mut self) {
        self.snapshot.selected.clear();
        self.snapshot.selection_anchor = None;
    }

    fn discard_missing_selection(&mut self, provider: &impl DirectoryReadPort) {
        if self.snapshot.selected.is_empty() && self.snapshot.selection_anchor.is_none() {
            return;
        }
        let saved_queries = self
            .snapshot
            .container
            .as_ref()
            .is_some_and(|container| container.0.as_str() == SAVED_QUERIES)
            .then(|| provider.saved_queries());
        let exists = |id: &ObjectId| match &saved_queries {
            Some(Ok(queries)) => queries.iter().any(|query| query.id == id.as_str()),
            Some(Err(_)) => true,
            None => !matches!(provider.lookup(id.clone()), Ok(None)),
        };
        self.snapshot.selected.retain(&exists);
        if self
            .snapshot
            .selection_anchor
            .as_ref()
            .is_some_and(|id| !exists(id))
        {
            self.snapshot.selection_anchor = None;
        }
    }

    fn select(&mut self, id: ObjectId, mode: SelectionMode) {
        let selected = &mut self.snapshot.selected;
        match mode {
            SelectionMode::Replace => {
                selected.clear();
                selected.push(id.clone());
            }
            SelectionMode::Toggle => {
                if let Some(index) = selected.iter().position(|item| *item == id) {
                    selected.remove(index);
                } else {
                    selected.push(id.clone());
                }
            }
            SelectionMode::Range => {
                let range = if let (Some(anchor), LoadState::Ready(rows)) =
                    (&self.snapshot.selection_anchor, &self.snapshot.rows)
                {
                    rows.iter()
                        .position(|row| row.id == *anchor)
                        .zip(rows.iter().position(|row| row.id == id))
                        .map(|(a, b)| &rows[a.min(b)..=a.max(b)])
                } else {
                    None
                };
                if let Some(range) = range {
                    for row in range {
                        if !selected.contains(&row.id) {
                            selected.push(row.id.clone());
                        }
                    }
                } else if !selected.contains(&id) {
                    selected.push(id.clone());
                }
            }
        }
        self.snapshot.selection_anchor = Some(id);
    }
}

fn branch(entry: Entry, children: Vec<ObjectId>) -> Branch {
    Branch {
        parent: entry.parent,
        path_item: CatalogPathItem {
            id: entry.id,
            name: entry.name,
        },
        children,
    }
}

fn sort_value(sort: SortKey, row: &CatalogRow) -> String {
    match sort {
        SortKey::Name => row.name.to_lowercase(),
        SortKey::Kind => format!("{:?}", row.kind),
        SortKey::Description => row.description.to_lowercase(),
    }
}

fn matches_filter(filter: KindFilter, kind: ObjectKind) -> bool {
    match filter {
        KindFilter::All => true,
        KindFilter::User => matches!(kind, ObjectKind::User | ObjectKind::Contact),
        KindFilter::Group => kind == ObjectKind::Group,
        KindFilter::Computer => matches!(kind, ObjectKind::Computer | ObjectKind::Printer),
        KindFilter::Ou => matches!(kind, ObjectKind::Unit | ObjectKind::Container),
    }
}

fn app_error(error: DirectoryError) -> AppError {
    AppError::OperationFailed {
        operation: error.operation,
        code: error.code,
        recovery: Recovery::Refresh,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::ports::DirectoryReadPort;
    use crate::infra::demo::DemoDirectory;

    fn catalog_state_with_provider(provider: &DemoDirectory) -> CatalogState {
        let mut state = CatalogState::new();
        state.dispatch(provider, CatalogCommand::Refresh);
        state
    }

    fn toggle_provider_is_gc(is_gc: bool) -> DemoDirectory {
        let mut provider = DemoDirectory::new();
        provider.set_domain_is_gc(is_gc);
        provider
    }

    #[test]
    fn catalog_tree_shows_global_catalog_row_when_domain_is_gc() {
        let provider = toggle_provider_is_gc(true);
        let state = catalog_state_with_provider(&provider);
        assert!(
            state
                .snapshot
                .tree
                .iter()
                .any(|row| row.container.name == "Global Catalog"),
            "GC row must exist when DomainInfo.is_gc is true"
        );
    }

    #[test]
    fn catalog_tree_hides_global_catalog_row_when_domain_is_not_gc() {
        let provider = toggle_provider_is_gc(false);
        let state = catalog_state_with_provider(&provider);
        assert!(
            !state
                .snapshot
                .tree
                .iter()
                .any(|row| row.container.name == "Global Catalog"),
            "GC row must be absent when DomainInfo.is_gc is false"
        );
    }

    #[test]
    fn catalog_tree_toggles_global_catalog_row_both_directions() {
        let provider = toggle_provider_is_gc(true);
        let state = catalog_state_with_provider(&provider);
        assert!(
            state
                .snapshot
                .tree
                .iter()
                .any(|row| row.container.name == "Global Catalog")
        );

        let provider = toggle_provider_is_gc(false);
        let state = catalog_state_with_provider(&provider);
        assert!(
            !state
                .snapshot
                .tree
                .iter()
                .any(|row| row.container.name == "Global Catalog")
        );

        let provider = toggle_provider_is_gc(true);
        let state = catalog_state_with_provider(&provider);
        assert!(
            state
                .snapshot
                .tree
                .iter()
                .any(|row| row.container.name == "Global Catalog")
        );
    }
}
