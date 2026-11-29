use std::{cell::RefCell, rc::Rc};

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, PhysicalSize, VecModel};

slint::slint! {
    #[edition = "1.19"]
    import { DirectoryWorkspace } from "ui/views/directory_workspace.slint";
    import { HomeView } from "ui/views/home_view.slint";
    import { DirectoryUi, DirectoryRow } from "ui/directory.slint";
    export { DirectoryUi, DirectoryRow }
    export component HomeFixture inherits Window {
        HomeView {}
    }
    export component CatalogFixture inherits Window {
        preferred-width: 700px;
        preferred-height: 490px;
        out property <bool> filter-available: workspace.filter-available;
        out property <float> filter-right: workspace.filter-right / 1px;
        out property <float> table-height: workspace.table-height / 1px;
        out property <float> first-row-center: workspace.first-row-center / 1px;
        out property <bool> row-context-open: workspace.row-context-open;
        out property <float> row-context-first-entry-x: workspace.row-context-first-entry-x / 1px;
        out property <float> row-context-first-entry-y: workspace.row-context-first-entry-y / 1px;
        out property <bool> description-visible: workspace.description-column-visible;
        workspace := DirectoryWorkspace {
            x: 0px;
            y: 0px;
            width: root.width;
            height: root.height;
        }
    }
}

struct Headless;

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
    }
}

fn fixture(width: u32, height: u32) -> CatalogFixture {
    slint::platform::set_platform(Box::new(Headless)).unwrap();
    let fixture = CatalogFixture::new().unwrap();
    fixture.window().set_size(PhysicalSize::new(width, height));
    fixture.show().unwrap();
    fixture
}

fn click(window: &slint::Window, x: f32, y: f32) {
    click_with(window, x, y, PointerEventButton::Left);
}

fn click_with(window: &slint::Window, x: f32, y: f32, button: PointerEventButton) {
    let position = LogicalPosition::new(x, y);
    window.dispatch_event(WindowEvent::PointerMoved { position });
    window.dispatch_event(WindowEvent::PointerPressed { position, button });
    window.dispatch_event(WindowEvent::PointerReleased { position, button });
}

#[test]
fn toolbar_creation_menu_opens_wizards_to_the_right_of_refresh() {
    slint::platform::set_platform(Box::new(Headless)).unwrap();
    let home = HomeFixture::new().unwrap();
    let ui = home.global::<DirectoryUi>();
    ui.set_current_key("it".into());
    ui.set_selected_count(1);
    let opened = Rc::new(RefCell::new(Vec::new()));
    ui.on_open_new_wizard({
        let opened = opened.clone();
        move |kind| opened.borrow_mut().push(kind.to_string())
    });
    home.show().unwrap();
    for width in [700, 1245] {
        home.window().set_size(PhysicalSize::new(width, 700));
        for (index, kind) in ["user", "group", "ou", "computer"].iter().enumerate() {
            click(home.window(), width as f32 - 50.0, 22.0);
            click(
                home.window(),
                width as f32 - 140.0,
                62.0 + index as f32 * 36.0,
            );
            assert_eq!(opened.borrow_mut().pop().as_deref(), Some(*kind));
        }
    }
}

#[test]
fn catalog_context_menu_opens_properties_for_the_clicked_row() {
    let fixture = fixture(700, 490);
    let ui = fixture.global::<DirectoryUi>();
    let row = DirectoryRow {
        key: "ivan".into(),
        name: "Иван".into(),
        ..Default::default()
    };
    ui.set_rows(Rc::new(VecModel::from(vec![row.clone()])).into());
    let weak = fixture.as_weak();
    ui.on_select_row(move |key| {
        if let Some(fixture) = weak.upgrade() {
            let ui = fixture.global::<DirectoryUi>();
            if key == row.key {
                ui.set_selected(row.clone());
                ui.set_selected_count(1);
            }
        }
    });
    let opened = Rc::new(RefCell::new(Vec::new()));
    ui.on_open_properties({
        let opened = opened.clone();
        move |key| opened.borrow_mut().push(key)
    });
    let row_y = fixture.get_first_row_center();
    click(fixture.window(), 50.0, row_y);
    assert_eq!(ui.get_selected().key.as_str(), "ivan");
    assert!(opened.borrow().is_empty());

    click_with(fixture.window(), 36.0, row_y, PointerEventButton::Right);
    assert!(fixture.get_row_context_open());
    click(
        fixture.window(),
        fixture.get_row_context_first_entry_x(),
        fixture.get_row_context_first_entry_y(),
    );
    assert_eq!(
        opened.borrow().as_slice(),
        &[slint::SharedString::from("ivan")]
    );
}

#[test]
fn catalog_icons_toggle_selection_and_header_clears_it() {
    let fixture = fixture(700, 490);
    let ui = fixture.global::<DirectoryUi>();
    let rows = [
        DirectoryRow {
            key: "folder".into(),
            name: "Папка".into(),
            container: true,
            ..Default::default()
        },
        DirectoryRow {
            key: "user".into(),
            name: "Пользователь".into(),
            ..Default::default()
        },
    ];
    ui.set_rows(Rc::new(VecModel::from(rows.to_vec())).into());

    let selected = Rc::new(RefCell::new(Vec::new()));
    ui.on_select_multi({
        let selected = selected.clone();
        let weak = fixture.as_weak();
        move |key, ctrl, shift| {
            assert!(ctrl && !shift);
            let mut selected = selected.borrow_mut();
            if let Some(index) = selected.iter().position(|item| *item == key) {
                selected.remove(index);
            } else {
                selected.push(key);
            }
            weak.unwrap()
                .global::<DirectoryUi>()
                .set_selected_count(selected.len() as i32);
        }
    });
    ui.on_select_row({
        let selected = selected.clone();
        let weak = fixture.as_weak();
        move |key| {
            assert!(key.is_empty(), "icon clicks must not replace selection");
            selected.borrow_mut().clear();
            weak.unwrap().global::<DirectoryUi>().set_selected_count(0);
        }
    });
    ui.on_browse(|_| panic!("icon clicks must not open a folder"));
    ui.on_open_properties(|_| panic!("icon clicks must not open properties"));

    let icon_x = 36.0;
    let first_row_y = fixture.get_first_row_center();
    let second_row_y = first_row_y + 32.0;
    let header_y = first_row_y - 32.0;
    click(fixture.window(), icon_x, first_row_y);
    click(fixture.window(), icon_x, second_row_y);
    assert_eq!(ui.get_selected_count(), 2);

    click(fixture.window(), icon_x, first_row_y);
    assert_eq!(selected.borrow().as_slice(), &[rows[1].key.clone()]);

    click(fixture.window(), icon_x, header_y);
    assert!(selected.borrow().is_empty());
    assert_eq!(ui.get_selected_count(), 0);
}

#[test]
fn catalog_filter_visible_at_min_size() {
    let fixture = fixture(700, 490);
    let ui = fixture.global::<DirectoryUi>();
    ui.set_kind_filter("computer".into());
    ui.set_query("Существующий запрос".into());
    assert!(fixture.get_filter_available());
    assert!(fixture.get_filter_right() > 0.0 && fixture.get_filter_right() < 700.0);
    assert_eq!(ui.get_kind_filter().as_str(), "computer");
    assert_eq!(ui.get_query().as_str(), "Существующий запрос");
}

#[test]
fn catalog_view_selection_keeps_height_on_practical_sizes() {
    let fixture = fixture(700, 490);
    let ui = fixture.global::<DirectoryUi>();
    let rows: Vec<_> = (0..10_000)
        .map(|index| DirectoryRow {
            key: format!("object-{index}").into(),
            name: "Одна длинная ветка каталога, правильно сокращённая до ширины колонки".into(),
            ..Default::default()
        })
        .collect();
    ui.set_rows(Rc::new(VecModel::from(rows)).into());
    for (width, height) in [(700, 490), (900, 600), (1240, 780), (530, 490)] {
        fixture.window().set_size(PhysicalSize::new(width, height));
        ui.set_selected_count(0);
        let initial = fixture.get_table_height();
        assert!(initial > 0.0);
        ui.set_selected_count(3);
        assert_eq!(initial, fixture.get_table_height());
        assert!(
            fixture.get_filter_right() < width as f32,
            "filter right {} at {width}x{height}",
            fixture.get_filter_right(),
        );
    }
    assert!(!fixture.get_description_visible());
}

#[test]
fn catalog_filter_stays_visible_at_supported_scales() {
    let fixture = fixture(700, 490);
    for scale_factor in [1.25, 1.5] {
        fixture
            .window()
            .dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor });
        fixture.window().set_size(PhysicalSize::new(
            (700.0 * scale_factor) as u32,
            (490.0 * scale_factor).round() as u32,
        ));
        assert!(fixture.get_filter_available());
        assert!(fixture.get_filter_right() < 700.0);
    }
}
