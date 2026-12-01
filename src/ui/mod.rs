pub mod slint_ui {
    slint::include_modules!();
}

mod bindings;
pub mod dialogs;
mod directory;
pub(crate) mod error;
pub mod ext;
pub mod accessibility;
mod navigation;
pub mod properties;
mod views;
pub mod window_manager;

pub use crate::run;
pub(crate) use directory::LegacySession;

use slint::ComponentHandle;

pub(crate) fn run_with<P>(
    new_session: impl Fn() -> LegacySession<P> + 'static,
) -> Result<(), slint::PlatformError>
where
    P: crate::directory_contracts::DirectoryReader
        + crate::directory_contracts::DirectoryEditor
        + 'static,
{
    let window = slint_ui::MainWindow::new()?;
    let navigation_controller = navigation::NavigationController::new();
    navigation_controller.init(&window);
    directory::init(&window, new_session);
    window.run()
}
