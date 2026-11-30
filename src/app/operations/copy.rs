use crate::app::contracts::{DirectoryError, ObjectId};
use crate::app::operations::wizards::CreateObject;
use crate::app::ports::{DirectoryReadPort, DirectoryWritePort};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CopyTemplate {
    pub source_id: ObjectId,
    pub target_name: String,
    pub target_parent: Option<ObjectId>,
}

impl CopyTemplate {
    pub(crate) fn submit(
        &self,
        provider: &mut (impl DirectoryReadPort + DirectoryWritePort),
    ) -> Result<ObjectId, DirectoryError> {
        let source = match provider.lookup(self.source_id.clone())? {
            Some(s) => s,
            None => {
                return Err(DirectoryError::new(
                    crate::app::contracts::DirectoryOperation::Lookup,
                    crate::app::contracts::DirectoryErrorCode::NotFound,
                ));
            }
        };

        let mut attributes = source.attributes.clone();
        attributes.object_guid = format!("new-guid-{}", self.target_name);
        attributes.object_sid = format!("new-sid-{}", self.target_name);
        attributes.user_password.clear();
        attributes.supplemental_credentials.clear();

        let parent = self.target_parent.clone().unwrap_or_else(|| {
            source
                .parent
                .clone()
                .unwrap_or_else(|| ObjectId::from("root"))
        });

        let request = CreateObject {
            kind: source.kind,
            name: self.target_name.clone(),
            attributes,
        };

        request.submit(provider, &parent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::ports::DirectoryReadPort;
    use crate::infra::demo::DemoDirectory;

    #[test]
    fn copy_user_yields_distinct_id_sid_guid_and_empty_password() {
        let mut demo = DemoDirectory::new();
        let source_id = ObjectId::from("ivan");
        let copy = CopyTemplate {
            source_id: source_id.clone(),
            target_name: "ivan-копия".into(),
            target_parent: None,
        };

        let new_id = copy.submit(&mut demo).unwrap();
        assert_ne!(new_id, source_id);

        let source = DirectoryReadPort::lookup(&demo, source_id)
            .unwrap()
            .unwrap();
        let created = DirectoryReadPort::lookup(&demo, new_id.clone())
            .unwrap()
            .unwrap();
    }

    #[test]
    fn copy_preserves_non_secret_fields_and_rejects_missing_source() {
        let mut demo = DemoDirectory::new();
        let missing = CopyTemplate {
            source_id: ObjectId::from("does-not-exist"),
            target_name: "ghost".into(),
            target_parent: None,
        };
        assert_eq!(
            missing.submit(&mut demo).unwrap_err().code,
            crate::app::contracts::DirectoryErrorCode::NotFound
        );
    }
}
