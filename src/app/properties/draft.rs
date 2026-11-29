use crate::app::contracts::{AdAttributes, AppError, AttributeValue, Entry, EntryPatch, ObjectId};

#[derive(Clone, PartialEq)]
pub struct DraftCopy {
    pub id: ObjectId,
    pub attributes: AdAttributes,
    pub is_dirty: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum Membership {
    MemberOf,
    Members,
}

impl DraftCopy {
    pub fn new(entry: &Entry) -> Self {
        Self {
            id: entry.id.clone(),
            attributes: entry.attributes.clone(),
            is_dirty: false,
        }
    }

    pub(crate) fn set_attribute(&mut self, name: &str, value: &str) {
        update_attribute_in_attrs(&mut self.attributes, name, value);
        self.is_dirty = true;
    }

    pub(crate) fn set_user_manager(&mut self, manager: Option<ObjectId>) {
        self.attributes.manager = manager;
        self.is_dirty = true;
    }

    pub(crate) fn clear_managed_by(&mut self) {
        self.attributes.managed_by = None;
        self.is_dirty = true;
    }

    pub(crate) fn add_membership(&mut self, membership: Membership, id: ObjectId) {
        self.membership_mut(membership).push(id);
        self.is_dirty = true;
    }

    pub(crate) fn remove_membership(&mut self, membership: Membership, index: usize) {
        let entries = self.membership_mut(membership);
        if index < entries.len() {
            entries.remove(index);
        }
        self.is_dirty = true;
    }

    pub(crate) fn set_primary_group(&mut self, id: u32) {
        self.attributes.primary_group_id = id;
        self.is_dirty = true;
    }

    fn membership_mut(&mut self, membership: Membership) -> &mut Vec<ObjectId> {
        match membership {
            Membership::MemberOf => &mut self.attributes.member_of,
            Membership::Members => &mut self.attributes.members,
        }
    }

    pub(crate) fn submit(
        &mut self,
        write: impl FnOnce(&ObjectId, AdAttributes) -> Result<(), AppError>,
    ) -> Result<(), AppError> {
        let result = write(&self.id, self.attributes.clone());
        self.is_dirty = result.is_err();
        result
    }
}

impl std::fmt::Debug for DraftCopy {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DraftCopy")
            .field("id", &self.id)
            .field("is_dirty", &self.is_dirty)
            .finish_non_exhaustive()
    }
}

pub fn update_attribute_in_attrs(attrs: &mut AdAttributes, name: &str, val_str: &str) {
    if val_str.is_empty() {
        attrs.set_attribute_value(name, AttributeValue::String(String::new()));
        attrs.custom_attributes.remove(name);
        if name == "userAccountControl" {
            attrs.user_account_control = 0;
        }
        return;
    }

    if name == "userAccountControl" {
        if let Ok(i) = val_str.parse::<u32>() {
            attrs.user_account_control = i;
        }
    }

    if let Some(existing) = attrs.get_attribute_value(name) {
        match existing {
            AttributeValue::Int(_) => {
                if let Ok(i) = val_str.parse::<i64>() {
                    attrs.set_attribute_value(name, AttributeValue::Int(i));
                }
            }
            AttributeValue::Bool(_) => {
                let b = val_str.eq_ignore_ascii_case("true") || val_str == "1";
                attrs.set_attribute_value(name, AttributeValue::Bool(b));
            }
            AttributeValue::MultiString(_) => {
                let parts: Vec<String> = val_str
                    .split(';')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                attrs.set_attribute_value(name, AttributeValue::MultiString(parts));
            }
            AttributeValue::DateTime(_) => {
                attrs.set_attribute_value(name, AttributeValue::DateTime(val_str.to_string()));
            }
            AttributeValue::Dn(_) => {
                attrs.set_attribute_value(name, AttributeValue::Dn(val_str.to_string()));
            }
            AttributeValue::Binary(_) => {
                attrs
                    .set_attribute_value(name, AttributeValue::Binary(val_str.as_bytes().to_vec()));
            }
            AttributeValue::String(_) => {
                attrs.set_attribute_value(name, AttributeValue::String(val_str.to_string()));
            }
        }
    } else {
        attrs.set_attribute_value(name, AttributeValue::String(val_str.to_string()));
    }
}

pub(crate) fn bulk_attributes(mut attributes: AdAttributes, patch: &EntryPatch) -> AdAttributes {
    macro_rules! apply {
        ($($field:ident),+ $(,)?) => {
            $(if let Some(value) = &patch.$field {
                attributes.$field.clone_from(value);
            })+
        };
    }
    apply!(
        description,
        office,
        telephone_number,
        title,
        department,
        company,
        manager,
        pwd_never_expires,
        is_disabled,
        street_address,
        city,
        state,
        postal_code,
        country,
    );
    attributes
}
