use std::rc::Rc;

use slint::{ComponentHandle, ModelRc, VecModel};

use super::NavigationController;
use crate::ui::slint_ui;

impl NavigationController {
    pub fn new() -> Self {
        Self {}
    }

    pub fn init(&self, window: &slint_ui::MainWindow) {
        let controller = window.global::<slint_ui::NavigationController>();
        let start = controller.get_current_page();
        let back_stack = Rc::new(VecModel::from(vec![start.clone()]));
        controller.set_back_stack(ModelRc::from(back_stack.clone()));

        let window = window.as_weak();
        controller.on_to_navigate(move |item| {
            if let Some(window) = window.upgrade() {
                let controller = window.global::<slint_ui::NavigationController>();
                controller.set_current_page(item.clone());
                if item == start {
                    back_stack.set_vec(vec![start.clone()]);
                } else {
                    back_stack.push(item);
                }
            }
        });
    }
}
