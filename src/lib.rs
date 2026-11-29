mod app;
mod bootstrap;
pub mod directory;
mod directory_contracts;
mod domain;
mod infra;
pub mod ui;

pub fn run() -> Result<(), slint::PlatformError> {
    ui::run_with(demo_session_factory())
}

fn demo_session_factory() -> impl Fn() -> ui::LegacySession<infra::demo::compat::SessionDirectory> {
    use std::{cell::Cell, rc::Rc};

    let next_session = Cell::new(1);
    move || {
        let id = next_session.get();
        next_session.set(id + 1);
        let runtime = Rc::new(bootstrap::DirectoryRuntime::new(app::contracts::SessionId(
            id,
        )));
        ui::LegacySession {
            provider: runtime.legacy_directory(),
            dispatch: Rc::new({
                let runtime = runtime.clone();
                move |command| runtime.dispatch(command)
            }),
            publish_change: Rc::new({
                let runtime = runtime.clone();
                move || runtime.publish_legacy_change()
            }),
            install_refresh: Box::new({
                let runtime = runtime.clone();
                move |refresh| runtime.install_legacy_refresh(refresh)
            }),
            retire: Box::new(move || runtime.retire()),
        }
    }
}
