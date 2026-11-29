use super::{Entry, ObjectId, ObjectKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedQuery {
    pub id: String,
    pub name: String,
    pub description: String,
    pub root_container: ObjectId,
    pub include_subcontainers: bool,
    pub ldap_filter: String,
}

pub fn matches_filter(entry: &Entry, filter: &str) -> bool {
    let filter = filter.trim();
    if filter.is_empty() || filter == "*" || filter == "(objectClass=*)" {
        return true;
    }

    if filter.starts_with("(&") && filter.ends_with(')') {
        let inner = &filter[2..filter.len() - 1];
        let sub_filters = split_clauses(inner);
        return sub_filters.iter().all(|f| matches_filter(entry, f));
    }

    if filter.starts_with("(|") && filter.ends_with(')') {
        let inner = &filter[2..filter.len() - 1];
        let sub_filters = split_clauses(inner);
        return sub_filters.iter().any(|f| matches_filter(entry, f));
    }

    if filter.starts_with("(!") && filter.ends_with(')') {
        let inner = &filter[2..filter.len() - 1];
        return !matches_filter(entry, inner);
    }

    let clean = if filter.starts_with('(') && filter.ends_with(')') {
        &filter[1..filter.len() - 1]
    } else {
        filter
    };

    if let Some((key, val)) = clean.split_once('=') {
        let key = key.trim();
        let val = val.trim();
        return match_key_val(entry, key, val);
    }

    true
}

fn split_clauses(s: &str) -> Vec<String> {
    let mut clauses = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    let chars: Vec<(usize, char)> = s.char_indices().collect();

    for (i, c) in chars {
        if c == '(' {
            if depth == 0 {
                start = i;
            }
            depth += 1;
        } else if c == ')' {
            depth -= 1;
            if depth == 0 {
                clauses.push(s[start..=i].to_string());
            }
        }
    }
    clauses
}

fn match_key_val(entry: &Entry, key: &str, val: &str) -> bool {
    let target = match key.to_ascii_lowercase().as_str() {
        "objectclass" => match entry.kind {
            ObjectKind::User => "user",
            ObjectKind::Group => "group",
            ObjectKind::Computer => "computer",
            ObjectKind::Unit => "organizationalunit",
            ObjectKind::Domain => "domain",
            ObjectKind::Contact => "contact",
            ObjectKind::SharedFolder => "volume",
            ObjectKind::Printer => "printqueue",
            ObjectKind::Container => "container",
        },
        "name" | "cn" => entry.name.as_str(),
        "samaccountname" => entry.attributes.sam_account_name.as_str(),
        "userprincipalname" => entry.attributes.user_principal_name.as_str(),
        "displayname" => entry.attributes.display_name.as_str(),
        "department" => entry.attributes.department.as_str(),
        "title" => entry.attributes.title.as_str(),
        "company" => entry.attributes.company.as_str(),
        "description" => entry.attributes.description.as_str(),
        "mail" => entry.attributes.mail.as_str(),
        _ => return false,
    };

    match_wildcard(target, val)
}

fn match_wildcard(text: &str, pattern: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    let text = text.to_lowercase();
    let pattern = pattern.to_lowercase();

    if let Some(prefix) = pattern.strip_suffix('*') {
        if let Some(substring) = prefix.strip_prefix('*') {
            text.contains(substring)
        } else {
            text.starts_with(prefix)
        }
    } else if let Some(suffix) = pattern.strip_prefix('*') {
        text.ends_with(suffix)
    } else {
        text == pattern
    }
}
