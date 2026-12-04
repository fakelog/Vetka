#![allow(deprecated)]

slint::slint! {
    import { NewUserWizard } from "ui/dialogs/new_user_wizard.slint";
    import { NewGroupDialog } from "ui/dialogs/new_group_dialog.slint";
    import { NewOuDialog } from "ui/dialogs/new_ou_dialog.slint";
    import { NewComputerDialog } from "ui/dialogs/new_computer_dialog.slint";
    import { ResetPasswordDialog } from "ui/dialogs/reset_password_dialog.slint";
    import { MoveDialog, ContainerItem } from "ui/dialogs/move_dialog.slint";
    import { RenameDialog } from "ui/dialogs/rename_dialog.slint";
    import { DeleteConfirmDialog } from "ui/dialogs/delete_confirm_dialog.slint";
    import { BulkDeleteDialog } from "ui/dialogs/bulk_delete_dialog.slint";
    import { ContentKind } from "ui/components/content_state.slint";
    import { FindWindow, SearchResultItem } from "ui/dialogs/find_window.slint";
    import { ObjectPickerDialog, ResolvedObject } from "ui/dialogs/object_picker_dialog.slint";
    import { DelegationWizard, DelegateItem } from "ui/dialogs/delegation_wizard.slint";
    import { FsmoDialog } from "ui/dialogs/fsmo_dialog.slint";
    import { RaiseDflDialog } from "ui/dialogs/raise_dfl_dialog.slint";
    import { DomainConnectionDialog } from "ui/dialogs/domain_connection_dialog.slint";
    import { AboutDialog } from "ui/dialogs/about_dialog.slint";

    export {
        NewUserWizard,
        NewGroupDialog,
        NewOuDialog,
        NewComputerDialog,
        ResetPasswordDialog,
        MoveDialog,
        ContainerItem,
        RenameDialog,
        DeleteConfirmDialog,
        BulkDeleteDialog,
        ContentKind,
        FindWindow,
        SearchResultItem,
        ObjectPickerDialog,
        ResolvedObject,
        DelegationWizard,
        DelegateItem,
        FsmoDialog,
        RaiseDflDialog,
        DomainConnectionDialog,
        AboutDialog,
    }
}

pub mod actions;
pub(crate) mod auth;
pub(crate) mod bulk_delete;
pub mod find;
pub mod wizards;

#[cfg(test)]
mod tests;

pub use actions::{
    DeleteConfirmDialogController, FsmoDialogController, MoveDialogController,
    RaiseDflDialogController, RenameDialogController, ResetPasswordDialogController,
};
pub use find::{FindWindowController, ObjectPickerDialogController};
pub use wizards::{
    DelegationWizardController, NewComputerDialogController, NewGroupDialogController,
    NewOuDialogController, NewUserWizardController,
};
