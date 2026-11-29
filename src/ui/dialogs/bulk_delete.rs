use std::rc::Rc;

use slint::{CloseRequestResponse, ComponentHandle, VecModel};

use crate::app::contracts::{
    AppCommand, AppEffect, AppUpdate, ObjectId, OperationDetails, OperationsCommand, RequestId,
    SubmitState, WindowId, WindowTarget,
};

use super::BulkDeleteDialog;

pub(crate) type Dispatch = Rc<dyn Fn(AppCommand) -> AppUpdate>;

pub(crate) fn show(
    dispatch: Dispatch,
    ids: Vec<ObjectId>,
    show_status: impl Fn(String) + 'static,
) -> Result<Option<BulkDeleteDialog>, slint::PlatformError> {
    let dialog = BulkDeleteDialog::new()?;
    let update = dispatch(AppCommand::Operations(
        OperationsCommand::RequestBulkDelete {
            origin: WindowId(0),
            ids,
        },
    ));
    let Some(request) = update.effects.iter().find_map(|effect| match effect {
        AppEffect::OpenWindow(route) => match route.request.target {
            WindowTarget::ConfirmBulkDelete { request } => Some(request),
            _ => None,
        },
        _ => None,
    }) else {
        return Ok(None);
    };
    let Some(OperationDetails::BulkDelete { targets, .. }) =
        update.operation.map(|operation| operation.details)
    else {
        cancel(&dispatch, request);
        return Ok(None);
    };
    let names: Vec<slint::SharedString> = targets
        .into_iter()
        .map(|target| target.name.into())
        .collect();
    dialog.set_targets(Rc::new(VecModel::from(names)).into());

    let weak = dialog.as_weak();
    dialog.on_decision({
        let dispatch = dispatch.clone();
        move |confirm| {
            if confirm {
                let update = dispatch(AppCommand::Operations(
                    OperationsCommand::ConfirmBulkDelete { request },
                ));
                if let Some(operation) = update.operation
                    && let OperationDetails::BulkDelete {
                        targets,
                        deleted: Some(deleted),
                    } = operation.details
                {
                    let status = if matches!(operation.submit, SubmitState::Failed(_)) {
                        format!(
                            "Удалено: {}. Не удалось удалить: {}.",
                            deleted,
                            targets.len() - deleted
                        )
                    } else {
                        format!("Удалено объектов: {}.", deleted)
                    };
                    show_status(status);
                }
            } else {
                cancel(&dispatch, request);
            }
            if let Some(dialog) = weak.upgrade() {
                let _ = dialog.hide();
            }
        }
    });
    let close_dispatch = dispatch.clone();
    dialog.window().on_close_requested(move || {
        cancel(&close_dispatch, request);
        CloseRequestResponse::HideWindow
    });
    if let Err(error) = dialog.show() {
        cancel(&dispatch, request);
        return Err(error);
    }
    Ok(Some(dialog))
}

fn cancel(dispatch: &Dispatch, request: RequestId) {
    dispatch(AppCommand::Operations(
        OperationsCommand::CancelBulkDelete { request },
    ));
}

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use slint::{
        PhysicalSize, VecModel,
        platform::{
            Key, Platform, WindowAdapter, WindowEvent,
            software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
        },
    };

    use super::*;
    use crate::{
        app::contracts::SessionId, bootstrap::DirectoryRuntime, directory::DirectoryReader,
    };

    struct Headless;

    impl Platform for Headless {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
            Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
        }
    }

    #[test]
    fn bulk_delete_dialog_defaults_to_cancel() {
        slint::platform::set_platform(Box::new(Headless)).unwrap();
        let dialog = BulkDeleteDialog::new().unwrap();
        dialog.set_targets(Rc::new(VecModel::from(vec!["Иван".into(), "Анна".into()])).into());
        let decision = Rc::new(Cell::new(None));
        dialog.on_decision({
            let decision = decision.clone();
            move |confirmed| decision.set(Some(confirmed))
        });
        dialog.window().set_size(PhysicalSize::new(480, 360));
        dialog.show().unwrap();
        dialog
            .window()
            .dispatch_event(WindowEvent::WindowActiveChanged(true));
        dialog.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Return.into(),
        });
        assert_eq!(decision.get(), Some(false));
    }

    #[test]
    fn bulk_delete_dialog_writes_only_on_confirmation() {
        slint::platform::set_platform(Box::new(Headless)).unwrap();
        let directory = crate::infra::demo::compat::SessionDirectory::new();
        let runtime = Rc::new(DirectoryRuntime::new(SessionId(1), directory.clone()));
        let _runtime_ref = runtime.clone();
        let dispatch: Dispatch = Rc::new(move |command| runtime.dispatch(command));
        let targets = vec![ObjectId::from("ivan"), ObjectId::from("anna")];
        let status = Rc::new(RefCell::new(String::new()));
        let open = || {
            show(dispatch.clone(), targets.clone(), {
                let status = status.clone();
                move |value| *status.borrow_mut() = value
            })
            .unwrap()
            .unwrap()
        };

        let dialog = open();
        assert!(targets.iter().all(|id| directory.lookup(id).is_some()));
        dialog.invoke_decision(false);
        assert!(targets.iter().all(|id| directory.lookup(id).is_some()));

        let dialog = open();
        dialog.invoke_decision(true);
        assert!(targets.iter().all(|id| directory.lookup(id).is_none()));
        assert_eq!(*status.borrow(), "Удалено объектов: 2.");
        dialog.invoke_decision(true);
        assert_eq!(*status.borrow(), "Удалено объектов: 2.");
    }
}
