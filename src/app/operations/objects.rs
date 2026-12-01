#![allow(dead_code)]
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
    fn operations_object_kind_drives_specialized_tab_rows() {
        let mut demo = DemoDirectory::new();
        let root = DirectoryReadPort::root(&demo).unwrap().id;
        let kinds = [
            (ObjectKind::User, "tuser"),
            (ObjectKind::Group, "tgroup"),
            (ObjectKind::Computer, "tcomp"),
            (ObjectKind::Unit, "tunit"),
            (ObjectKind::Contact, "tcontact"),
            (ObjectKind::SharedFolder, "tshare"),
            (ObjectKind::Printer, "tprinter"),
            (ObjectKind::Container, "tcontainer"),
            (ObjectKind::Domain, "tdomain"),
        ];
        for (kind, name) in kinds {
            let id = ObjectId::from(name);
            DirectoryWritePort::create_entry(
                &mut demo,
                &root,
                kind,
                name,
                AdAttributes {
                    sam_account_name: name.into(),
                    ..Default::default()
                },
            )
            .expect("create entry");
            let entry = DirectoryReadPort::lookup(&demo, id.clone())
                .unwrap()
                .expect("entry exists");
            let rows = crate::ui::properties::specialized_tab_rows(kind);
            assert!(
                !rows.is_empty(),
                "ObjectKind {kind:?} must render specialized tab rows"
            );
            let names: Vec<&str> = rows.iter().map(|r| r.0).collect();
            assert!(
                names.contains(&"msTSAllowDialIn"),
                "{kind:?} must include Dial-in"
            );
            assert!(
                names.contains(&"msTSEnvironment"),
                "{kind:?} must include Environment"
            );
            assert!(
                names.contains(&"msTSRemoteControl"),
                "{kind:?} must include Remote Control"
            );
            assert!(
                names.contains(&"msRADIUSCallbackNumber"),
                "{kind:?} must include RDS"
            );
            let model = crate::ui::properties::build_attributes_model(&entry.attributes, kind);
            for (name, syntax, is_mandatory) in rows {
                let row = model
                    .iter()
                    .find(|r| r.name == name || r.name == name.replace("ms", ""));
                assert!(
                    row.is_some(),
                    "specialized row {name} must appear in attribute editor model for {kind:?}"
                );
                if let Some(row) = row {
                    assert_eq!(row.syntax, syntax);
                    assert_eq!(row.is_mandatory, is_mandatory);
                }
            }
        }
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
