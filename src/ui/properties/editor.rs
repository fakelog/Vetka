// Vetka M4 — schema-driven attribute editor renderer.
// B owns this file. Does NOT touch ui/properties/* tab files (A owns),
// infra/ldap (C owns), operations/objects.rs write commands (A owns).

use crate::app::contracts::AdAttributes;
use crate::directory::{ObjectId, ObjectKind, ReverseRefTable, SchemaCatalog};

/// The renderer model: one row per attribute descriptor, filtered by the
/// active filter mode and the object's current values.
#[derive(Clone, Debug)]
pub struct AttributeEditorModel {
    pub rows: Vec<AttributeRow>,
    pub filter_mode: FilterMode,
    pub filter_text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterMode {
    All = 0,
    SetOnly = 1,
    Required = 2,
    Optional = 3,
    ReadOnly = 4,
}

impl Default for FilterMode {
    fn default() -> Self {
        Self::All
    }
}

#[derive(Clone, Debug)]
pub struct AttributeRow {
    pub name: String,
    pub syntax: String,
    pub value: String,
    pub is_set: bool,
    pub is_mandatory: bool,
    pub is_read_only: bool,
    pub is_optional: bool,
    pub only_set: bool,
}

impl AttributeEditorModel {
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            filter_mode: FilterMode::default(),
            filter_text: String::new(),
        }
    }

    /// Build the model from the schema catalog + the object's current attrs
    /// + the reverse-ref table (for memberOf).
    pub fn build(
        &mut self,
        object_id: &ObjectId,
        kind: ObjectKind,
        attrs: &AdAttributes,
        reverse: &ReverseRefTable,
        catalog: &SchemaCatalog,
    ) {
        self.rows.clear();
        let descriptors = catalog.for_kind(kind);

        for desc in descriptors {
            let wire = attrs
                .get_attribute_value(desc.name)
                .map(|v| v.as_display_string())
                .unwrap_or_default();
            let is_set = !wire.is_empty();

            // memberOf is computed from reverse refs, never stored.
            let (value, is_set) = if desc.name == "memberOf" {
                let member_of = reverse.member_of(object_id);
                let joined = member_of
                    .iter()
                    .map(|id| id.as_str())
                    .collect::<Vec<_>>()
                    .join("; ");
                let joined_clone = joined.clone();
                (joined, !joined_clone.is_empty())
            } else {
                (wire, is_set)
            };

            let syntax_str = desc.syntax.as_str().to_string();

            self.rows.push(AttributeRow {
                name: desc.name.to_string(),
                syntax: syntax_str,
                value,
                is_set,
                is_mandatory: desc.required,
                is_read_only: desc.read_only,
                is_optional: desc.optional,
                only_set: desc.only_set,
            });
        }
    }

    /// Apply the active filter + text search; returns the visible subset.
    pub fn visible_rows(&self) -> Vec<&AttributeRow> {
        self.rows
            .iter()
            .filter(|row| {
                let matches_text = self.filter_text.is_empty()
                    || row
                        .name
                        .to_lowercase()
                        .contains(&self.filter_text.to_lowercase());
                let matches_mode = match self.filter_mode {
                    FilterMode::All => true,
                    FilterMode::SetOnly => row.is_set,
                    FilterMode::Required => row.is_mandatory,
                    FilterMode::Optional => row.is_optional,
                    FilterMode::ReadOnly => row.is_read_only,
                };
                matches_text && matches_mode
            })
            .collect()
    }

    /// Parse + validate a user edit for a named row; returns the wire string
    /// or None when the input is invalid (renderer must NOT silently clear).
    pub fn commit_edit(
        &self,
        name: &str,
        raw: &str,
        catalog: &SchemaCatalog,
        kind: ObjectKind,
    ) -> Option<String> {
        let desc = catalog.for_kind(kind).iter().find(|d| d.name == name)?;
        desc.syntax.parse(raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::directory::ObjectId;

    fn stub_attrs() -> AdAttributes {
        let mut attrs = AdAttributes::default();
        attrs.display_name = "Иван".into();
        attrs.sam_account_name = "iorlov".into();
        attrs
    }

    #[test]
    fn filter_set_only_shows_only_set_rows() {
        let catalog = SchemaCatalog::new();
        let reverse = ReverseRefTable::new();
        let mut model = AttributeEditorModel::new();
        model.build(
            &ObjectId::new("ivan"),
            ObjectKind::User,
            &stub_attrs(),
            &reverse,
            &catalog,
        );
        model.filter_mode = FilterMode::SetOnly;

        let visible = model.visible_rows();
        assert!(visible.iter().all(|r| r.is_set));
        assert!(visible.iter().any(|r| r.name == "displayName"));
    }

    #[test]
    fn filter_required_shows_mandatory_rows() {
        let catalog = SchemaCatalog::new();
        let reverse = ReverseRefTable::new();
        let mut model = AttributeEditorModel::new();
        model.build(
            &ObjectId::new("ivan"),
            ObjectKind::User,
            &stub_attrs(),
            &reverse,
            &catalog,
        );
        model.filter_mode = FilterMode::Required;

        let visible = model.visible_rows();
        assert!(visible.iter().all(|r| r.is_mandatory));
        assert!(visible.iter().any(|r| r.name == "sAMAccountName"));
    }

    #[test]
    fn filter_optional_shows_optional_rows() {
        let catalog = SchemaCatalog::new();
        let reverse = ReverseRefTable::new();
        let mut model = AttributeEditorModel::new();
        model.build(
            &ObjectId::new("ivan"),
            ObjectKind::User,
            &stub_attrs(),
            &reverse,
            &catalog,
        );
        model.filter_mode = FilterMode::Optional;

        let visible = model.visible_rows();
        assert!(visible.iter().all(|r| r.is_optional));
    }

    #[test]
    fn filter_read_only_shows_read_only_rows() {
        let catalog = SchemaCatalog::new();
        let reverse = ReverseRefTable::new();
        let mut model = AttributeEditorModel::new();
        model.build(
            &ObjectId::new("ivan"),
            ObjectKind::User,
            &stub_attrs(),
            &reverse,
            &catalog,
        );
        model.filter_mode = FilterMode::ReadOnly;

        let visible = model.visible_rows();
        assert!(visible.iter().all(|r| r.is_read_only));
        assert!(visible.iter().any(|r| r.name == "objectGUID"));
    }

    #[test]
    fn member_of_computed_from_reverse_refs() {
        let catalog = SchemaCatalog::new();
        let mut reverse = ReverseRefTable::new();
        let group = ObjectId::new("admins");
        let user = ObjectId::new("ivan");
        reverse.insert(user.clone(), group.clone(), "member");

        let mut model = AttributeEditorModel::new();
        model.build(
            &ObjectId::new("ivan"),
            ObjectKind::User,
            &stub_attrs(),
            &reverse,
            &catalog,
        );

        let member_of_row = model.rows.iter().find(|r| r.name == "memberOf");
        assert!(member_of_row.is_some());
        let row = member_of_row.unwrap();
        assert!(row.is_set);
        assert!(row.value.contains("admins"));
    }

    #[test]
    fn commit_edit_rejects_invalid_int() {
        let catalog = SchemaCatalog::new();
        let model = AttributeEditorModel::new();
        assert!(
            model
                .commit_edit(
                    "userAccountControl",
                    "not-a-number",
                    &catalog,
                    ObjectKind::User
                )
                .is_none()
        );
    }

    #[test]
    fn commit_edit_accepts_valid_boolean() {
        let catalog = SchemaCatalog::new();
        let model = AttributeEditorModel::new();
        assert_eq!(
            model.commit_edit("msTSAllowDialIn", "TRUE", &catalog, ObjectKind::User),
            Some("TRUE".into())
        );
        assert_eq!(
            model.commit_edit("msTSAllowDialIn", "false", &catalog, ObjectKind::User),
            Some("FALSE".into())
        );
        assert_eq!(
            model.commit_edit("msTSAllowDialIn", "maybe", &catalog, ObjectKind::User),
            None
        );
    }
}
