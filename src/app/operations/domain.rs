use std::collections::HashSet;

use crate::app::{
    contracts::{DirectoryError, ObjectId, WindowId, WindowResult},
    operations::fsmo,
    ports::DirectoryWritePort,
};

pub(crate) enum DomainChange<'a> {
    TransferRole { role: &'a str, target: &'a str },
    RaiseLevel(&'a str),
}

impl DomainChange<'_> {
    pub(crate) fn submit(
        self,
        provider: &mut impl DirectoryWritePort,
        confirm: &str,
    ) -> Result<String, DirectoryError> {
        match self {
            Self::TransferRole { role, target } => {
                let _message = fsmo::submit_fsmo_transfer_err(provider, role, target, confirm)?;
                Ok(_message)
            }
            Self::RaiseLevel(level) => {
                provider.raise_dfl(level)?;
                Ok(format!("Функциональный уровень домена повышен до {level}"))
            }
        }
    }
}

pub(crate) fn delegation_choices(origin: WindowId, result: WindowResult) -> Option<Vec<ObjectId>> {
    let WindowResult::ObjectsSelected {
        origin: source,
        ids,
    } = result
    else {
        return None;
    };
    if origin != source {
        return None;
    }

    let mut seen = HashSet::new();
    Some(
        ids.into_iter()
            .filter(|id| seen.insert(id.clone()))
            .collect(),
    )
}

pub(crate) fn delegation_next_step(step: i32, has_delegates: bool) -> i32 {
    match step {
        1 | 3 => step + 1,
        2 if has_delegates => 3,
        _ => step,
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
    fn operations_domain_transfers_role_and_raises_level() {
        let mut demo = DemoDirectory::new();
        let target = "DC2.vetka.example";
        DomainChange::TransferRole {
            role: "pdc_emulator",
            target,
        }
        .submit(&mut demo, "PDC Emulator")
        .unwrap();
        assert_eq!(
            DirectoryReadPort::domain_info(&demo)
                .unwrap()
                .fsmo
                .pdc_emulator,
            target
        );
        let level = "Windows Server 2025";
        DomainChange::RaiseLevel(level)
            .submit(&mut demo, "")
            .unwrap();
        assert_eq!(DirectoryReadPort::domain_info(&demo).unwrap().dfl, level);
    }

    #[test]
    fn operations_domain_only_accepts_choices_returning_to_the_wizard() {
        let origin = WindowId(7);
        let ids = vec!["first".into(), "second".into(), "first".into()];
        let result = WindowResult::ObjectsSelected {
            origin,
            ids: ids.clone(),
        };
        assert_eq!(delegation_choices(WindowId(8), result.clone()), None);
        assert_eq!(delegation_choices(origin, result), Some(ids[..2].to_vec()));
        assert_eq!(
            delegation_choices(origin, WindowResult::Cancelled { origin }),
            None
        );
        assert_eq!(delegation_next_step(2, false), 2);
        assert_eq!(delegation_next_step(2, true), 3);
    }

    #[test]
    fn operations_domain_rejects_unknown_target_without_transferring() {
        let mut demo = DemoDirectory::new();
        let before = DirectoryReadPort::domain_info(&demo).unwrap();
        assert_eq!(
            DomainChange::TransferRole {
                role: "pdc_emulator",
                target: ""
            }
            .submit(&mut demo, "PDC Emulator")
            .unwrap_err()
            .code,
            DirectoryErrorCode::NotFound
        );
        assert_eq!(DirectoryReadPort::domain_info(&demo).unwrap(), before);
    }
}
