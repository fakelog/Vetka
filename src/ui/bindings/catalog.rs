use std::rc::Rc;

use slint::{ComponentHandle, VecModel};

use crate::app::contracts::{
    CatalogRow, CatalogSnapshot, EmptyReason, KindFilter, LoadState, ObjectKind, SortKey,
};
use crate::ui::slint_ui::{DirectoryKind, DirectoryRow, DirectoryUi, MainWindow};

pub(crate) fn publish(window: &MainWindow, snapshot: &CatalogSnapshot) {
    let ui = window.global::<DirectoryUi>();
    ui.set_catalog_load_state(match snapshot.rows {
        LoadState::Idle => 1,
        LoadState::Loading => 2,
        LoadState::Failed(_) => 3,
        _ => 0,
    });
    ui.set_catalog_empty_reason(match snapshot.rows {
        LoadState::Empty(EmptyReason::ContainerEmpty) => 1,
        LoadState::Empty(EmptyReason::FilterNoMatches) => 2,
        LoadState::Empty(EmptyReason::SearchNoMatches) => 3,
        _ => 0,
    });
    let visible = match &snapshot.rows {
        LoadState::Ready(rows) => rows.as_slice(),
        _ => &[],
    };
    let rows: Vec<_> = visible
        .iter()
        .map(|row| {
            let mut projected = to_row(row);
            projected.selected = snapshot.selected.contains(&row.id);
            projected
        })
        .collect();
    let selected = if snapshot.selected.len() == 1 {
        rows.iter()
            .find(|row| row.selected)
            .cloned()
            .unwrap_or_default()
    } else {
        DirectoryRow::default()
    };

    ui.set_selected_count(snapshot.selected.len() as i32);
    ui.set_draft(selected.description.clone());
    ui.set_selected(selected);
    ui.set_rows(Rc::new(VecModel::from(rows)).into());

    let tree: Vec<_> = snapshot
        .tree
        .iter()
        .map(|branch| DirectoryRow {
            key: branch.container.id.as_str().into(),
            name: branch.container.name.as_str().into(),
            container: true,
            object_kind: DirectoryKind::Unit,
            depth: branch.depth as i32,
            expandable: branch.expandable,
            expanded: branch.expanded,
            ..DirectoryRow::default()
        })
        .collect();
    ui.set_tree(Rc::new(VecModel::from(tree)).into());
    if let Some(last) = snapshot.path.last() {
        ui.set_current_key(last.id.as_str().into());
        ui.set_current_name(last.name.as_str().into());
    }
    ui.set_location(
        snapshot
            .path
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>()
            .join(" / ")
            .into(),
    );
    ui.set_can_go_up(snapshot.path.len() > 1);
    ui.set_can_go_back(snapshot.can_go_back);
    ui.set_can_go_forward(snapshot.can_go_forward);
    ui.set_query(snapshot.query.as_str().into());
    ui.set_sort_column(match snapshot.sort {
        SortKey::Name => 0,
        SortKey::Kind => 1,
        SortKey::Description => 2,
    });
    ui.set_sort_ascending(snapshot.ascending);
    ui.set_kind_filter(
        match snapshot.filter {
            KindFilter::All => "all",
            KindFilter::User => "user",
            KindFilter::Group => "group",
            KindFilter::Computer => "computer",
            KindFilter::Ou => "ou",
        }
        .into(),
    );
    let [users, groups, computers] = snapshot.counts;
    ui.set_total_users(users as i32);
    ui.set_total_groups(groups as i32);
    ui.set_total_computers(computers as i32);
}

fn to_row(row: &CatalogRow) -> DirectoryRow {
    let (kind, object_kind) = match row.kind {
        ObjectKind::Domain => ("Домен", DirectoryKind::Domain),
        ObjectKind::Unit => ("Подразделение", DirectoryKind::Unit),
        ObjectKind::User => ("Пользователь", DirectoryKind::User),
        ObjectKind::Group => ("Группа", DirectoryKind::Group),
        ObjectKind::Computer => ("Компьютер", DirectoryKind::Computer),
        ObjectKind::Contact => ("Контакт", DirectoryKind::User),
        ObjectKind::SharedFolder => ("Общая папка", DirectoryKind::Unit),
        ObjectKind::Printer => ("Принтер", DirectoryKind::Computer),
        ObjectKind::Container => ("Контейнер", DirectoryKind::Unit),
    };
    DirectoryRow {
        key: row.id.as_str().into(),
        name: row.name.as_str().into(),
        kind: kind.into(),
        object_kind,
        container: row.kind.is_container(),
        description: row.description.as_str().into(),
        ..DirectoryRow::default()
    }
}
