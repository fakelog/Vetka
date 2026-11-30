// Vetka M4 — schema-driven attribute editor
// Syntax descriptors + attribute descriptors + member/memberOf/reverse-ref semantics.
// B owns this file. Do NOT touch ui/properties/* tab files (A owns), infra/ldap (C owns),
// operations/objects.rs write commands (A owns).

use super::{ObjectId, ObjectKind};
use std::collections::HashMap;

/// Syntax descriptor for the attribute editor renderer.
/// Each variant carries the renderer hint + parse/format rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyntaxDescriptor {
    /// Free-form UTF-8 string.
    String,
    /// Signed 64-bit integer; parser accepts -?[0-9]+ only.
    Int,
    /// Boolean; parser accepts TRUE/FALSE (case-insensitive) + 1/0.
    Boolean,
    /// Closed set of named values; carries the allowed value list.
    Enum(&'static [&'static str]),
    /// Ordered list of strings; rendered as a multi-row editor.
    MultiValued,
    /// Distinguished name; renderer reuses the string widget with DN validation hint.
    DN,
    /// SDDL security descriptor; renderer shows a read-only text area.
    SecurityDescriptor,
    /// Bitmask of named flags; carries the flag table (name -> bit).
    Bitmask(&'static [(&'static str, u64)]),
}

impl SyntaxDescriptor {
    /// Slint-facing syntax name (matches attribute_editor.slint `edit_syntax` values).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::String => "String",
            Self::Int => "Integer",
            Self::Boolean => "Boolean",
            Self::Enum(_) => "Enum",
            Self::MultiValued => "MultiString",
            Self::DN => "DistinguishedName",
            Self::SecurityDescriptor => "SecurityDescriptor",
            Self::Bitmask(_) => "Bitmask",
        }
    }

    /// Parse a display string into the wire value for this syntax.
    /// Returns None when the input does not conform (renderer must not silently clear).
    pub fn parse(self, raw: &str) -> Option<String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        match self {
            Self::String | Self::DN | Self::SecurityDescriptor => Some(trimmed.to_string()),
            Self::Int => {
                if trimmed.chars().all(|c| c.is_ascii_digit() || c == '-') {
                    Some(trimmed.to_string())
                } else {
                    None
                }
            }
            Self::Boolean => {
                let upper = trimmed.to_uppercase();
                match upper.as_str() {
                    "TRUE" | "1" => Some("TRUE".into()),
                    "FALSE" | "0" => Some("FALSE".into()),
                    _ => None,
                }
            }
            Self::Enum(allowed) => {
                let upper = trimmed.to_uppercase();
                if allowed.iter().any(|v| v.to_uppercase() == upper) {
                    Some(trimmed.to_string())
                } else {
                    None
                }
            }
            Self::MultiValued => {
                // Split on ';' and trim each item; drop empties.
                let items: Vec<String> = trimmed
                    .split(';')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                if items.is_empty() {
                    None
                } else {
                    Some(items.join(";"))
                }
            }
            Self::Bitmask(flags) => {
                // Accept either a numeric literal or a space-separated flag list.
                if let Ok(num) = trimmed.parse::<u64>() {
                    return Some(num.to_string());
                }
                let mut mask: u64 = 0;
                for token in trimmed.split_whitespace() {
                    let upper = token.to_uppercase();
                    let found = flags.iter().find(|(name, _)| name.to_uppercase() == upper);
                    match found {
                        Some((_, bit)) => mask |= *bit,
                        None => return None,
                    }
                }
                if mask == 0 && !trimmed.is_empty() {
                    None
                } else {
                    Some(mask.to_string())
                }
            }
        }
    }

    /// Format a wire value for display in the editor.
    pub fn format(self, wire: &str) -> String {
        match self {
            Self::Boolean => wire.to_uppercase(),
            Self::Bitmask(_) => wire.to_string(),
            _ => wire.to_string(),
        }
    }
}

/// Attribute descriptor: one row in the schema-driven editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeDescriptor {
    pub name: &'static str,
    pub syntax: SyntaxDescriptor,
    /// Required: must be non-empty to save.
    pub required: bool,
    /// Read-only: rendered but not editable (e.g. objectGUID, objectSid).
    pub read_only: bool,
    /// Only-set: shown only when the attribute already has a value.
    pub only_set: bool,
    /// Optional: shown in the "Optional" filter; mutually exclusive with required.
    pub optional: bool,
}

impl AttributeDescriptor {
    pub fn new(name: &'static str, syntax: SyntaxDescriptor) -> Self {
        Self {
            name,
            syntax,
            required: false,
            read_only: false,
            only_set: false,
            optional: false,
        }
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    pub fn only_set(mut self) -> Self {
        self.only_set = true;
        self
    }

    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    /// Filter classification for the renderer's filter_mode.
    /// 0 = All, 1 = Set only, 2 = Mandatory, 3 = Optional, 4 = Read-only.
    pub fn filter_class(&self, is_set: bool) -> &'static str {
        if self.read_only {
            "read-only"
        } else if self.required {
            "required"
        } else if self.optional {
            "optional"
        } else if self.only_set && !is_set {
            "only-set-hidden"
        } else {
            "all"
        }
    }
}

/// Reverse-reference table: for a given object, which other objects point at it
/// via a named attribute (e.g. `member` → group membership).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReverseRefTable {
    /// owner_id -> Vec<(referencing_object_id, attribute_name)>
    refs: HashMap<ObjectId, Vec<(ObjectId, &'static str)>>,
}

impl ReverseRefTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, owner: ObjectId, referrer: ObjectId, attr: &'static str) {
        self.refs.entry(owner).or_default().push((referrer, attr));
    }

    /// memberOf for `id`: all referrer ids whose `attr` is "member".
    pub fn member_of(&self, id: &ObjectId) -> Vec<ObjectId> {
        self.refs
            .get(id)
            .map(|list| {
                list.iter()
                    .filter(|(_, attr)| *attr == "member")
                    .map(|(referrer, _)| referrer.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// All reverse refs (for the "References" tab).
    pub fn all_refs(&self, id: &ObjectId) -> Vec<(ObjectId, &'static str)> {
        self.refs.get(id).cloned().unwrap_or_default()
    }
}

/// The schema catalog: one descriptor list per ObjectKind.
#[derive(Clone, Debug, Default)]
pub struct SchemaCatalog {
    pub per_kind: HashMap<ObjectKind, Vec<AttributeDescriptor>>,
}

impl SchemaCatalog {
    pub fn new() -> Self {
        let mut catalog = Self::default();
        catalog.seed_defaults();
        catalog
    }

    fn seed_defaults(&mut self) {
        // User attributes
        self.per_kind.insert(
            ObjectKind::User,
            vec![
                AttributeDescriptor::new("displayName", SyntaxDescriptor::String).required(),
                AttributeDescriptor::new("sAMAccountName", SyntaxDescriptor::String).required(),
                AttributeDescriptor::new("userPrincipalName", SyntaxDescriptor::String).optional(),
                AttributeDescriptor::new("mail", SyntaxDescriptor::String).optional(),
                AttributeDescriptor::new(
                    "userAccountControl",
                    SyntaxDescriptor::Bitmask(&[
                        ("ACCOUNTDISABLE", 0x0002),
                        ("PASSWD_NOTREQD", 0x0020),
                        ("PASSWD_CANT_CHANGE", 0x0040),
                        ("ENCRYPTED_TEXT_PWD_ALLOWED", 0x0080),
                        ("NORMAL_ACCOUNT", 0x0200),
                        ("DONT_EXPIRE_PASSWORD", 0x1000),
                        ("SMARTCARD_REQUIRED", 0x0400),
                        ("TRUSTED_FOR_DELEGATION", 0x0800),
                    ]),
                )
                .read_only(),
                AttributeDescriptor::new("objectGUID", SyntaxDescriptor::String).read_only(),
                AttributeDescriptor::new("objectSid", SyntaxDescriptor::String).read_only(),
                AttributeDescriptor::new("msTSAllowDialIn", SyntaxDescriptor::Boolean).optional(),
                AttributeDescriptor::new("memberOf", SyntaxDescriptor::MultiValued).read_only(),
            ],
        );

        // Group attributes
        self.per_kind.insert(
            ObjectKind::Group,
            vec![
                AttributeDescriptor::new("displayName", SyntaxDescriptor::String).required(),
                AttributeDescriptor::new("sAMAccountName", SyntaxDescriptor::String).required(),
                AttributeDescriptor::new("member", SyntaxDescriptor::MultiValued).only_set(),
                AttributeDescriptor::new("managedBy", SyntaxDescriptor::DN).optional(),
            ],
        );

        // Computer attributes
        self.per_kind.insert(
            ObjectKind::Computer,
            vec![
                AttributeDescriptor::new("dNSHostName", SyntaxDescriptor::String).required(),
                AttributeDescriptor::new("operatingSystem", SyntaxDescriptor::String).optional(),
                AttributeDescriptor::new(
                    "userAccountControl",
                    SyntaxDescriptor::Bitmask(&[
                        ("ACCOUNTDISABLE", 0x0002),
                        ("WORKSTATION_TRUST_ACCOUNT", 0x1000),
                    ]),
                )
                .read_only(),
            ],
        );

        // OU / Container
        self.per_kind.insert(
            ObjectKind::Unit,
            vec![
                AttributeDescriptor::new("displayName", SyntaxDescriptor::String).required(),
                AttributeDescriptor::new("description", SyntaxDescriptor::String).optional(),
            ],
        );
    }

    pub fn for_kind(&self, kind: ObjectKind) -> &[AttributeDescriptor] {
        self.per_kind
            .get(&kind)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syntax_round_trip_string() {
        let s = SyntaxDescriptor::String;
        assert_eq!(s.parse("hello"), Some("hello".into()));
        assert_eq!(s.format("hello"), "hello");
    }

    #[test]
    fn syntax_round_trip_int() {
        let s = SyntaxDescriptor::Int;
        assert_eq!(s.parse("42"), Some("42".into()));
        assert_eq!(s.parse("-7"), Some("-7".into()));
        assert_eq!(s.parse("abc"), None);
        assert_eq!(s.format("42"), "42");
    }

    #[test]
    fn syntax_round_trip_boolean() {
        let s = SyntaxDescriptor::Boolean;
        assert_eq!(s.parse("TRUE"), Some("TRUE".into()));
        assert_eq!(s.parse("false"), Some("FALSE".into()));
        assert_eq!(s.parse("1"), Some("TRUE".into()));
        assert_eq!(s.parse("0"), Some("FALSE".into()));
        assert_eq!(s.parse("maybe"), None);
    }

    #[test]
    fn syntax_round_trip_enum() {
        let s = SyntaxDescriptor::Enum(&["global", "domainLocal", "universal"]);
        assert_eq!(s.parse("global"), Some("global".into()));
        assert_eq!(s.parse("DOMAINLOCAL"), Some("DOMAINLOCAL".into()));
        assert_eq!(s.parse("bogus"), None);
    }

    #[test]
    fn syntax_round_trip_multivalued() {
        let s = SyntaxDescriptor::MultiValued;
        assert_eq!(s.parse("a; b; c"), Some("a;b;c".into()));
        assert_eq!(s.parse("   "), None);
    }

    #[test]
    fn syntax_round_trip_dn() {
        let s = SyntaxDescriptor::DN;
        assert_eq!(
            s.parse("CN=Users,DC=vetka,DC=local"),
            Some("CN=Users,DC=vetka,DC=local".into())
        );
    }

    #[test]
    fn syntax_round_trip_security_descriptor() {
        let s = SyntaxDescriptor::SecurityDescriptor;
        assert_eq!(
            s.parse("O:DAG:DAD:(A;;GA;;;SY)"),
            Some("O:DAG:DAD:(A;;GA;;;SY)".into())
        );
    }

    #[test]
    fn syntax_round_trip_bitmask() {
        let s = SyntaxDescriptor::Bitmask(&[("FLAG_A", 1), ("FLAG_B", 2)]);
        assert_eq!(s.parse("3"), Some("3".into()));
        assert_eq!(s.parse("FLAG_A FLAG_B"), Some("3".into()));
        assert_eq!(s.parse("FLAG_X"), None);
    }

    #[test]
    fn filter_classification() {
        let req = AttributeDescriptor::new("x", SyntaxDescriptor::String).required();
        let ro = AttributeDescriptor::new("y", SyntaxDescriptor::String).read_only();
        let opt = AttributeDescriptor::new("z", SyntaxDescriptor::String).optional();
        let only = AttributeDescriptor::new("w", SyntaxDescriptor::String).only_set();

        assert_eq!(req.filter_class(false), "required");
        assert_eq!(ro.filter_class(true), "read-only");
        assert_eq!(opt.filter_class(false), "optional");
        assert_eq!(only.filter_class(false), "only-set-hidden");
        assert_eq!(only.filter_class(true), "all");
    }

    #[test]
    fn member_of_reverse_ref() {
        let mut table = ReverseRefTable::new();
        let group = ObjectId::new("admins");
        let user = ObjectId::new("ivan");
        table.insert(user.clone(), group.clone(), "member");

        let member_of = table.member_of(&user);
        assert_eq!(member_of, vec![group]);
        assert!(table.member_of(&ObjectId::new("nobody")).is_empty());
    }

    #[test]
    fn catalog_for_kind() {
        let catalog = SchemaCatalog::new();
        let user_attrs = catalog.for_kind(ObjectKind::User);
        assert!(
            user_attrs
                .iter()
                .any(|a| a.name == "sAMAccountName" && a.required)
        );
        assert!(
            user_attrs
                .iter()
                .any(|a| a.name == "objectGUID" && a.read_only)
        );
    }
}
