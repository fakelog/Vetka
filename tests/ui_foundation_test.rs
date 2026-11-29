use std::rc::Rc;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{Color, ComponentHandle};

slint::slint! {
    #[edition = "1.19"]
    import { Theme, ThemeFixture, ControlsFixture, CompositionFixture, ContentKind } from "tests/fixtures/ui_foundation.slint";
    export { Theme, ThemeFixture, ControlsFixture, CompositionFixture, ContentKind }
}

struct Headless;

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
    }
}

fn theme_fixture() -> ThemeFixture {
    slint::platform::set_platform(Box::new(Headless)).unwrap();
    ThemeFixture::new().unwrap()
}

#[test]
fn theme_matches_specified_palette() {
    let fixture = theme_fixture();
    let theme = fixture.global::<Theme>();
    for (role, actual, rgb) in [
        ("canvas", theme.get_canvas(), 0xf4f6f4),
        ("surface", theme.get_surface(), 0xffffff),
        ("surface hover", theme.get_surface_hovered(), 0xeef3ef),
        ("surface selected", theme.get_surface_selected(), 0xe5f2e9),
        ("surface disabled", theme.get_surface_disabled(), 0xe8ede9),
        ("text", theme.get_text(), 0x152720),
        ("muted text", theme.get_text_muted(), 0x51665e),
        ("disabled text", theme.get_text_disabled(), 0x4f6057),
        ("divider", theme.get_divider(), 0xd0dbd4),
        ("control border", theme.get_control_border(), 0x73867b),
        ("accent", theme.get_accent(), 0x06674e),
        ("accent hover", theme.get_accent_hover(), 0x087a5c),
        ("accent pressed", theme.get_accent_pressed(), 0x044f3c),
        ("on accent", theme.get_on_accent(), 0xffffff),
        ("focus", theme.get_focus(), 0x06674e),
        ("dark-surface focus", theme.get_focus_dark(), 0x6ee7b7),
        ("sidebar", theme.get_sidebar_bg(), 0x163228),
        ("sidebar hover", theme.get_sidebar_hover(), 0x224739),
        ("sidebar selected", theme.get_sidebar_active(), 0x2b5745),
        ("sidebar text", theme.get_sidebar_fg(), 0xffffff),
        (
            "sidebar muted text",
            theme.get_sidebar_text_muted(),
            0xc8ddd2,
        ),
        ("danger", theme.get_danger(), 0xc5221f),
        ("danger hover", theme.get_danger_hover(), 0xa81c19),
        ("danger pressed", theme.get_danger_pressed(), 0x8b1412),
        ("on danger", theme.get_on_danger(), 0xffffff),
        ("error text", theme.get_error_ink(), 0x991b1b),
        ("error background", theme.get_error_bg(), 0xfef2f2),
        ("warning text", theme.get_warning_ink(), 0x78350f),
        ("warning background", theme.get_warning_bg(), 0xfffbeb),
        ("success text", theme.get_success_ink(), 0x14532d),
        ("success background", theme.get_success_bg(), 0xf0fdf4),
        ("info text", theme.get_info_ink(), 0x1e40af),
        ("info background", theme.get_info_bg(), 0xeff6ff),
    ] {
        assert_eq!(actual, Color::from_argb_encoded(0xff000000 | rgb), "{role}");
    }
}

#[test]
fn theme_matches_specified_metrics() {
    let fixture = theme_fixture();
    let theme = fixture.global::<Theme>();

    let spaces = [
        theme.get_space_1(),
        theme.get_space_2(),
        theme.get_space_3(),
        theme.get_space_4(),
        theme.get_space_5(),
        theme.get_space_6(),
        theme.get_space_8(),
        theme.get_space_10(),
    ];
    assert_eq!(spaces, [4., 8., 12., 16., 20., 24., 32., 40.]);

    for (metric, actual, expected) in [
        ("small radius", theme.get_radius_small(), 4.),
        ("medium radius", theme.get_radius_medium(), 8.),
        ("large radius", theme.get_radius_large(), 12.),
        ("row height", theme.get_row_height(), 32.),
        (
            "compact control height",
            theme.get_control_height_compact(),
            32.,
        ),
        ("control height", theme.get_control_height(), 36.),
        ("icon target minimum", theme.get_icon_target_min(), 24.),
        ("divider thickness", theme.get_divider_width(), 1.),
        (
            "default shell width",
            theme.get_shell_default_width(),
            1241.,
        ),
        (
            "default shell height",
            theme.get_shell_default_height(),
            735.,
        ),
        ("minimum shell width", theme.get_shell_min_width(), 700.),
        ("minimum shell height", theme.get_shell_min_height(), 490.),
        (
            "wide shell threshold",
            theme.get_shell_wide_min_width(),
            1080.,
        ),
        (
            "medium shell threshold",
            theme.get_shell_medium_min_width(),
            880.,
        ),
        (
            "regular shell height threshold",
            theme.get_shell_comfortable_min_height(),
            580.,
        ),
        ("wide sidebar", theme.get_sidebar_wide_width(), 241.),
        ("medium sidebar", theme.get_sidebar_medium_width(), 208.),
        ("toolbar height", theme.get_shell_toolbar_height(), 56.),
        (
            "list description threshold",
            theme.get_list_description_min_width(),
            560.,
        ),
    ] {
        assert_eq!(actual, expected, "{metric}");
    }

    let typography = [
        (
            theme.get_title_size(),
            theme.get_title_line_height(),
            theme.get_title_weight(),
        ),
        (
            theme.get_section_size(),
            theme.get_section_line_height(),
            theme.get_section_weight(),
        ),
        (
            theme.get_body_size(),
            theme.get_body_line_height(),
            theme.get_body_weight(),
        ),
        (
            theme.get_secondary_size(),
            theme.get_secondary_line_height(),
            theme.get_secondary_weight(),
        ),
    ];
    assert_eq!(
        typography,
        [
            (24., 32., 700),
            (16., 24., 600),
            (14., 20., 400),
            (12., 16., 400)
        ]
    );
    assert_eq!(theme.get_label_weight(), 600);
    assert_eq!(theme.get_secondary_emphasis_weight(), 600);
    assert!(theme.get_selection_indicator_width() > 0.);
    assert!(theme.get_focus_width() > 0.);
    assert!(theme.get_focus_gap() > 0.);
}

fn luminance(color: Color) -> f64 {
    assert_eq!(color.alpha(), 255, "theme contrast requires opaque colors");
    fn linearize(channel: u8) -> f64 {
        let srgb = f64::from(channel) / 255.;
        if srgb <= 0.04045 {
            srgb / 12.92
        } else {
            ((srgb + 0.055) / 1.055).powf(2.4)
        }
    }

    0.2126 * linearize(color.red())
        + 0.7152 * linearize(color.green())
        + 0.0722 * linearize(color.blue())
}

fn assert_contrast(pair: &str, foreground: Color, background: Color, minimum: f64) {
    let foreground = luminance(foreground);
    let background = luminance(background);
    let ratio = (foreground.max(background) + 0.05) / (foreground.min(background) + 0.05);
    assert!(
        ratio >= minimum,
        "{pair} has contrast {ratio:.2}:1, expected {minimum}:1"
    );
}

#[test]
fn theme_contrast_meets_thresholds_in_assigned_states() {
    let fixture = theme_fixture();
    let theme = fixture.global::<Theme>();
    for (state, background) in [
        ("canvas", theme.get_canvas()),
        ("surface", theme.get_surface()),
        ("hover", theme.get_surface_hovered()),
        ("selected", theme.get_surface_selected()),
    ] {
        assert_contrast(state, theme.get_text(), background, 4.5);
        assert_contrast(state, theme.get_text_muted(), background, 4.5);
        assert_contrast(state, theme.get_control_border(), background, 3.);
        assert_contrast(state, theme.get_focus(), background, 3.);
    }
    assert_contrast(
        "disabled text",
        theme.get_text_disabled(),
        theme.get_surface_disabled(),
        4.5,
    );
    assert_contrast(
        "disabled control border",
        theme.get_control_border(),
        theme.get_surface_disabled(),
        3.,
    );
    assert_contrast(
        "selection indicator",
        theme.get_selection_indicator(),
        theme.get_surface_selected(),
        3.,
    );

    for (state, background) in [
        ("sidebar", theme.get_sidebar_bg()),
        ("sidebar hover", theme.get_sidebar_hover()),
        ("sidebar selected", theme.get_sidebar_active()),
    ] {
        assert_contrast(state, theme.get_sidebar_fg(), background, 4.5);
        assert_contrast(state, theme.get_sidebar_text_muted(), background, 4.5);
        assert_contrast(state, theme.get_focus_dark(), background, 3.);
    }
    assert_contrast(
        "sidebar selection indicator",
        theme.get_sidebar_active_indicator(),
        theme.get_sidebar_active(),
        3.,
    );

    for (state, foreground, background) in [
        ("primary", theme.get_on_accent(), theme.get_accent()),
        (
            "primary hover",
            theme.get_on_accent(),
            theme.get_accent_hover(),
        ),
        (
            "primary pressed",
            theme.get_on_accent(),
            theme.get_accent_pressed(),
        ),
        ("danger", theme.get_on_danger(), theme.get_danger()),
        (
            "danger hover",
            theme.get_on_danger(),
            theme.get_danger_hover(),
        ),
        (
            "danger pressed",
            theme.get_on_danger(),
            theme.get_danger_pressed(),
        ),
    ] {
        assert_contrast(state, foreground, background, 4.5);
        assert_contrast(state, theme.get_focus_gap_color(), background, 3.);
    }
    assert_contrast(
        "focus outline and gap",
        theme.get_focus(),
        theme.get_focus_gap_color(),
        3.,
    );
    for (status, foreground, background) in [
        ("error", theme.get_error_ink(), theme.get_error_bg()),
        ("warning", theme.get_warning_ink(), theme.get_warning_bg()),
        ("success", theme.get_success_ink(), theme.get_success_bg()),
        ("info", theme.get_info_ink(), theme.get_info_bg()),
    ] {
        assert_contrast(status, foreground, background, 4.5);
    }
}

#[test]
fn theme_preserves_existing_screen_tokens() {
    let fixture = theme_fixture();
    let theme = fixture.global::<Theme>();
    assert_eq!(theme.get_ink(), theme.get_text());
    assert_eq!(theme.get_muted(), theme.get_text_muted());
    assert_eq!(theme.get_green(), theme.get_accent());
    assert_eq!(theme.get_white(), Color::from_argb_encoded(0xffffffff));
    assert_eq!(theme.get_line(), theme.get_divider());
    assert_eq!(theme.get_border(), theme.get_divider());
    assert_eq!(theme.get_soft(), theme.get_surface_selected());
    assert_eq!(theme.get_accent_soft(), theme.get_surface_selected());
    assert_eq!(theme.get_surface_active(), theme.get_surface_selected());
    assert_eq!(
        theme.get_surface_hover(),
        Color::from_argb_encoded(0xfff3f7f4)
    );
    assert_eq!(
        theme.get_border_hover(),
        Color::from_argb_encoded(0xffb8c9bf)
    );
    assert_eq!(
        theme.get_sidebar_fg_muted(),
        Color::from_argb_encoded(0xff94b5a7)
    );
    assert_eq!(theme.get_danger_soft(), theme.get_error_bg());
    assert_eq!(theme.get_danger_border(), theme.get_error_border());
    assert_eq!(theme.get_radius_sm(), 3.);
    assert_eq!(theme.get_radius_md(), 4.);
    assert_eq!(theme.get_radius_lg(), 6.);
    assert_eq!(theme.get_row_height_dense(), 32.);
}

fn controls_fixture() -> ControlsFixture {
    slint::platform::set_platform(Box::new(Headless)).unwrap();
    let fixture = ControlsFixture::new().unwrap();
    fixture
        .window()
        .set_size(slint::PhysicalSize::new(320, 280));
    fixture.show().unwrap();
    fixture
        .window()
        .dispatch_event(slint::platform::WindowEvent::WindowActiveChanged(true));
    fixture
}

fn click(window: &slint::Window, x: f32, y: f32) {
    use slint::platform::{PointerEventButton, WindowEvent};
    let position = slint::LogicalPosition::new(x, y);
    let button = PointerEventButton::Left;
    window.dispatch_event(WindowEvent::PointerMoved { position });
    window.dispatch_event(WindowEvent::PointerPressed { position, button });
    window.dispatch_event(WindowEvent::PointerReleased { position, button });
}

fn press(window: &slint::Window, text: slint::SharedString) {
    use slint::platform::WindowEvent;
    window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window.dispatch_event(WindowEvent::KeyReleased { text });
}

#[test]
fn controls_button_activates_once_and_honors_disabled() {
    use slint::platform::{Key, WindowEvent};
    let fixture = controls_fixture();
    click(fixture.window(), 24.0, 24.0);
    assert_eq!(fixture.get_activations(), 1);
    fixture.invoke_focus_button();
    press(fixture.window(), Key::Return.into());
    fixture
        .window()
        .dispatch_event(WindowEvent::KeyPressRepeated {
            text: Key::Return.into(),
        });
    assert_eq!(fixture.get_activations(), 2);
    fixture.set_enabled(false);
    click(fixture.window(), 24.0, 24.0);
    press(fixture.window(), Key::Space.into());
    assert_eq!(fixture.get_activations(), 2);
}

#[test]
fn controls_field_projection_does_not_submit_or_edit() {
    use slint::platform::Key;
    let fixture = controls_fixture();
    fixture.set_value("Иван".into());
    assert_eq!((fixture.get_edits(), fixture.get_commits()), (0, 0));
    fixture.invoke_focus_field();
    press(fixture.window(), "а".into());
    assert_eq!(fixture.get_edits(), 1);
    assert!(fixture.get_value().contains('а'));
    press(fixture.window(), Key::Return.into());
    assert_eq!(fixture.get_commits(), 1);
}

#[test]
fn controls_filter_projection_does_not_emit_user_choice() {
    let fixture = controls_fixture();
    fixture.set_current(1);
    assert_eq!(fixture.get_filter_choices(), 0);
    fixture.set_current(0);
    click(fixture.window(), 24.0, 152.0);
    click(fixture.window(), 24.0, 235.0);
    assert_eq!(fixture.get_current(), 1);
    assert_eq!(fixture.get_filter_choices(), 1);
}

#[test]
fn controls_filter_accepts_keyboard_choice_and_escape() {
    use slint::platform::Key;
    let fixture = controls_fixture();
    click(fixture.window(), 24.0, 152.0);
    press(fixture.window(), Key::DownArrow.into());
    press(fixture.window(), Key::Return.into());
    assert_eq!(
        (fixture.get_current(), fixture.get_filter_choices()),
        (1, 1)
    );
    press(fixture.window(), Key::Return.into());
    press(fixture.window(), Key::UpArrow.into());
    press(fixture.window(), Key::Escape.into());
    assert_eq!(
        (fixture.get_current(), fixture.get_filter_choices()),
        (1, 1)
    );
}

#[test]
fn composition_scrolls_body_and_keeps_actions_reachable() {
    slint::platform::set_platform(Box::new(Headless)).unwrap();
    let fixture = CompositionFixture::new().unwrap();
    fixture
        .window()
        .set_size(slint::PhysicalSize::new(320, 260));
    fixture.show().unwrap();
    assert!(fixture.get_content_body_height() > fixture.get_visible_body_height());
    let action_y = fixture.get_footer_bottom() - 18.0;
    assert!(action_y > 0.0 && action_y < 260.0);
    click(fixture.window(), 250.0, action_y);
    assert_eq!(fixture.get_frame_actions(), 1);
    fixture.set_busy(true);
    click(fixture.window(), 250.0, action_y);
    assert_eq!(fixture.get_frame_actions(), 1);
}

#[test]
fn composition_distinguishes_state_and_selected_semantics() {
    slint::platform::set_platform(Box::new(Headless)).unwrap();
    let fixture = CompositionFixture::new().unwrap();
    for (state, title, can_retry) in [
        (ContentKind::Idle, "", true),
        (ContentKind::Loading, "Загрузка…", false),
        (ContentKind::Ready, "", false),
        (ContentKind::Empty, "Нет данных", true),
        (ContentKind::Error, "Не удалось загрузить", true),
    ] {
        fixture.set_current_state(state);
        assert_eq!(fixture.get_displayed_title().as_str(), title);
        assert_eq!(fixture.get_action_available(), can_retry);
    }
    assert_eq!(fixture.get_row_label().as_str(), "Иван, выбрано");
    assert_eq!(fixture.get_sort_label().as_str(), "Имя, по возрастанию");
}
