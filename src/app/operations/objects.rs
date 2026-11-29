use crate::app::{
    contracts::{DeleteMode, DirectoryError, ObjectId},
    ports::DirectoryWritePort,
};

pub(crate) enum ObjectChange<'a> {
    Rename(&'a str),
    Move(&'a ObjectId),
    ResetPassword {
        password: &'a str,
        must_change: bool,
        unlock: bool,
    },
    Delete(DeleteMode),
}

impl ObjectChange<'_> {
    pub(crate) fn submit(
        self,
        provider: &mut impl DirectoryWritePort,
        id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        match self {
            Self::Rename(name) => provider.rename(id, name),
            Self::Move(target) => provider.move_entry(id, target),
            Self::ResetPassword {
                password,
                must_change,
                unlock,
            } => provider.reset_password(id, password, must_change, unlock),
            Self::Delete(mode) => provider.delete(id.clone(), mode),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MoveError {
    MissingTarget,
    SameContainer,
    SelfTarget,
}

pub(crate) fn move_target(
    target: &str,
    current: Option<&ObjectId>,
    object: &ObjectId,
) -> Result<ObjectId, MoveError> {
    if target.is_empty() {
        return Err(MoveError::MissingTarget);
    }
    let target = ObjectId::from(target);
    if current == Some(&target) {
        return Err(MoveError::SameContainer);
    }
    if &target == object {
        return Err(MoveError::SelfTarget);
    }
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        app::{
            contracts::{AdAttributes, DirectoryErrorCode, ObjectKind},
            ports::DirectoryReadPort,
        },
        infra::demo::DemoDirectory,
    };

    #[test]
    fn operations_object_rename_move_password_and_guards() {
        let mut demo = DemoDirectory::new();
        let id = ObjectId::from("ivan");
        let root = DirectoryReadPort::root(&demo).unwrap().id;
        assert_eq!(move_target("", None, &id), Err(MoveError::MissingTarget));
        assert_eq!(
            move_target(root.as_str(), Some(&root), &id),
            Err(MoveError::SameContainer)
        );
        assert_eq!(
            move_target(id.as_str(), None, &id),
            Err(MoveError::SelfTarget)
        );
        ObjectChange::Rename("Новое имя")
            .submit(&mut demo, &id)
            .unwrap();
        ObjectChange::Move(&root).submit(&mut demo, &id).unwrap();
        ObjectChange::ResetPassword {
            password: "test-only",
            must_change: true,
            unlock: true,
        }
        .submit(&mut demo, &id)
        .unwrap();
        let entry = DirectoryReadPort::lookup(&demo, id).unwrap().unwrap();
        assert_eq!(entry.name, "Новое имя");
        assert_eq!(entry.parent, Some(root));
        assert!(entry.attributes.must_change_pwd);
        assert!(!entry.attributes.is_locked);
    }

    #[test]
    fn operations_object_delete_distinguishes_protection_and_recursive_confirmation() {
        let mut demo = DemoDirectory::new();
        let root = DirectoryReadPort::root(&demo).unwrap().id;
        let create = |provider: &mut DemoDirectory, parent: &ObjectId, name, protect| {
            DirectoryWritePort::create_entry(
                provider,
                parent,
                ObjectKind::Unit,
                name,
                AdAttributes {
                    sam_account_name: name.into(),
                    protect_from_accidental_deletion: protect,
                    ..Default::default()
                },
            )
            .unwrap()
        };
        let protected = create(&mut demo, &root, "protected-case", true);
        let container = create(&mut demo, &root, "container-case", false);
        let child = create(&mut demo, &container, "child-case", false);
        let empty = create(&mut demo, &root, "empty-case", false);

        assert_eq!(
            ObjectChange::Delete(DeleteMode::ExplicitSubtree)
                .submit(&mut demo, &protected)
                .unwrap_err()
                .code,
            DirectoryErrorCode::ProtectedObject
        );
        assert_eq!(
            ObjectChange::Delete(DeleteMode::ObjectOnly)
                .submit(&mut demo, &container)
                .unwrap_err()
                .code,
            DirectoryErrorCode::ContainerNotEmpty
        );
        ObjectChange::Delete(DeleteMode::ObjectOnly)
            .submit(&mut demo, &empty)
            .unwrap();
        ObjectChange::Delete(DeleteMode::ExplicitSubtree)
            .submit(&mut demo, &container)
            .unwrap();
        for id in [empty, container, child] {
            assert!(DirectoryReadPort::lookup(&demo, id).unwrap().is_none());
        }
    }
}
