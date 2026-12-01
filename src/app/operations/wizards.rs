#![allow(dead_code)]
use crate::app::contracts::{AdAttributes, DirectoryError, ObjectId};
use crate::app::ports::DirectoryWritePort;
use crate::domain::ObjectKind;

pub(crate) struct CreateObject {
    pub kind: ObjectKind,
    pub name: String,
    pub attributes: AdAttributes,
}

impl CreateObject {
    pub(crate) fn submit(
        mut self,
        provider: &mut impl DirectoryWritePort,
        parent: &ObjectId,
    ) -> Result<ObjectId, DirectoryError> {
        self.attributes.object_class = match self.kind {
            ObjectKind::User => "user",
            ObjectKind::Group => "group",
            ObjectKind::Unit => "organizationalUnit",
            ObjectKind::Computer => "computer",
            _ => {
                return Err(DirectoryError::new(
                    crate::app::contracts::DirectoryOperation::CreateEntry,
                    crate::app::contracts::DirectoryErrorCode::Unsupported,
                ));
            }
        }
        .into();
        provider.create_entry(parent, self.kind, &self.name, self.attributes)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UserStepError {
    MissingLogon,
    MissingDisplayName,
    PasswordMismatch,
}

pub(crate) fn next_user_step(
    step: i32,
    logon: &str,
    display_name: &str,
    password_matches: bool,
) -> Result<i32, UserStepError> {
    use UserStepError::*;
    match step {
        1 if logon.trim().is_empty() => Err(MissingLogon),
        1 if display_name.trim().is_empty() => Err(MissingDisplayName),
        1 => Ok(2),
        2 if !password_matches => Err(PasswordMismatch),
        2 => Ok(3),
        _ => Ok(step),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        app::{contracts::DirectoryErrorCode, ports::DirectoryReadPort},
        infra::demo::DemoDirectory,
    };

    #[test]
    fn operations_create_user_steps_validate_name_and_password_confirmation() {
        assert_eq!(
            next_user_step(1, " ", "Иван", true),
            Err(UserStepError::MissingLogon)
        );
        assert_eq!(
            next_user_step(1, "ivan", " ", true),
            Err(UserStepError::MissingDisplayName)
        );
        assert_eq!(next_user_step(1, "ivan", "Иван", true), Ok(2));
        assert_eq!(
            next_user_step(2, "", "", false),
            Err(UserStepError::PasswordMismatch)
        );
        assert_eq!(next_user_step(2, "", "", true), Ok(3));
        assert_eq!(next_user_step(3, "", "", true), Ok(3));
    }

    #[test]
    fn operations_create_four_object_types_with_typed_failure_on_duplicate() {
        let mut demo = DemoDirectory::new();
        let parent = ObjectId::from("people");
        for (kind, name, class) in [
            (ObjectKind::User, "operations-user", "user"),
            (ObjectKind::Group, "operations-group", "group"),
            (ObjectKind::Computer, "operations-workstation", "computer"),
            (ObjectKind::Unit, "operations-unit", "organizationalUnit"),
        ] {
            let request = || CreateObject {
                kind,
                name: name.into(),
                attributes: AdAttributes {
                    sam_account_name: name.into(),
                    ..Default::default()
                },
            };
            let id = request().submit(&mut demo, &parent).unwrap();
            let created = DirectoryReadPort::lookup(&demo, id.clone())
                .unwrap()
                .unwrap();
            assert_eq!((created.kind, created.parent), (kind, Some(parent.clone())));
            assert_eq!(created.attributes.object_class, class);
            let duplicate = request().submit(&mut demo, &parent).unwrap_err();
            assert_eq!(duplicate.code, DirectoryErrorCode::Conflict);
            assert_eq!(
                DirectoryReadPort::lookup(&demo, id).unwrap().unwrap().name,
                name
            );
        }
    }
}
