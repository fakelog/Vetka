mod slint_ui {
    slint::include_modules!();
}

use slint::ComponentHandle;

pub struct ErrorHandler {}

impl ErrorHandler {
    pub fn new() -> Self {
        Self {}
    }

    fn init(&self) -> slint_ui::ErrorDialog {
        let window = slint_ui::ErrorDialog::new().expect("Cannot create error dialog");

        window
    }

    pub fn show_error_dialog(&self, text: &str) {
        let error_dialog = self.init();

        error_dialog.set_error(text.into());
        let _ = error_dialog.show();
    }
}
