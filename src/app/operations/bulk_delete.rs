use std::collections::HashSet;

use crate::app::{
    contracts::{CatalogPathItem, DeleteMode, DirectoryError, ObjectId, RequestId},
    ports::{DirectoryReadPort, DirectoryWritePort},
};

#[derive(Default)]
pub(crate) struct BulkDelete {
    pending: Option<(RequestId, Vec<CatalogPathItem>)>,
}

pub(crate) struct BulkDeleteOutcome {
    pub targets: Vec<CatalogPathItem>,
    pub deleted: usize,
    pub last_error: Option<DirectoryError>,
}

impl BulkDelete {
    pub fn request(
        &mut self,
        request: RequestId,
        ids: Vec<ObjectId>,
        provider: &impl DirectoryReadPort,
    ) -> Option<&[CatalogPathItem]> {
        if self.pending.is_some() {
            return None;
        }
        let mut seen = HashSet::new();
        let targets: Vec<_> = ids
            .into_iter()
            .filter(|id| seen.insert(id.clone()))
            .map(|id| CatalogPathItem {
                name: provider
                    .lookup(id.clone())
                    .ok()
                    .flatten()
                    .map_or_else(|| id.as_str().to_string(), |entry| entry.name),
                id,
            })
            .collect();
        if targets.len() < 2 {
            return None;
        }
        self.pending = Some((request, targets));
        self.pending.as_ref().map(|(_, targets)| targets.as_slice())
    }

    pub fn cancel(&mut self, request: RequestId) {
        if self.pending.as_ref().is_some_and(|(id, _)| *id == request) {
            self.pending = None;
        }
    }

    pub fn confirm(
        &mut self,
        request: RequestId,
        provider: &mut impl DirectoryWritePort,
    ) -> Option<BulkDeleteOutcome> {
        if !self.pending.as_ref().is_some_and(|(id, _)| *id == request) {
            return None;
        }

        let (_, targets) = self.pending.take()?;
        let mut deleted = 0;
        let mut last_error = None;
        for target in &targets {
            match provider.delete(target.id.clone(), DeleteMode::ObjectOnly) {
                Ok(()) => deleted += 1,
                Err(error) => last_error = Some(error),
            }
        }
        Some(BulkDeleteOutcome {
            targets,
            deleted,
            last_error,
        })
    }
}
