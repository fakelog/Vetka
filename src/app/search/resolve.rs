use super::{SearchState, search_error};
use crate::app::{
    contracts::{
        AppError, CatalogRow, DirectoryError, EmptyReason, Entry, LoadState, ObjectId,
        ResolvedName, SearchSpec, ValidationField, ValidationReason,
    },
    ports::DirectoryReadPort,
};

impl SearchState {
    pub(super) fn resolve(&mut self, provider: &impl DirectoryReadPort, input: &str) {
        self.clear_resolution();
        self.resolution = LoadState::Loading;
        let result = input
            .split([';', ',', '\n'])
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(|name| lookup_name(provider, name).map(|entry| (name, entry)))
            .collect::<Result<Vec<_>, _>>();
        let resolved = match result {
            Ok(resolved) => resolved,
            Err(error) => {
                self.resolution = LoadState::Failed(search_error(error));
                return;
            }
        };
        if resolved.is_empty() {
            self.resolution = LoadState::Failed(AppError::Validation {
                field: ValidationField::Name,
                reason: ValidationReason::Required,
            });
            return;
        }
        self.snapshot.resolved_names = resolved
            .into_iter()
            .map(|(name, entry)| ResolvedName {
                input: name.into(),
                object: entry.map(|entry| {
                    self.display_names
                        .insert(entry.id.clone(), entry.attributes.display_name.clone());
                    CatalogRow::from(entry)
                }),
            })
            .collect();
        self.resolution = if self
            .snapshot
            .resolved_names
            .iter()
            .any(|name| name.object.is_some())
        {
            LoadState::Ready(())
        } else {
            LoadState::Empty(EmptyReason::SearchNoMatches)
        };
    }
}

fn lookup_name(
    provider: &impl DirectoryReadPort,
    token: &str,
) -> Result<Option<Entry>, DirectoryError> {
    if let Some(entry) = provider.lookup(ObjectId::from(token))? {
        return Ok(Some(entry));
    }
    let lower = token.to_lowercase();
    Ok(provider
        .find(SearchSpec::Quick {
            query: lower.clone(),
        })?
        .into_iter()
        .find(|entry| {
            entry.id.as_str().eq_ignore_ascii_case(&lower)
                || entry.name.to_lowercase().contains(&lower)
                || entry.attributes.sam_account_name.to_lowercase() == lower
                || entry.attributes.display_name.to_lowercase() == lower
        }))
}
