use super::{Entry, ObjectId, ObjectKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedQuery {
    pub id: String,
    pub name: String,
    pub description: String,
    pub root_container: ObjectId,
    pub include_subcontainers: bool,
    pub ldap_filter: String,
    pub folder: Option<String>,
}

pub fn matches_filter(entry: &Entry, filter: &str) -> bool {
    let filter = filter.trim();
    if filter.is_empty() || filter == "*" || filter == "(objectClass=*)" {
        return true;
    }

    if filter.starts_with("(&") && filter.ends_with(')') {
        let inner = &filter[2..filter.len() - 1];
        return split_clauses(inner)
            .iter()
            .all(|f| matches_filter(entry, f));
    }
    if filter.starts_with("(|") && filter.ends_with(')') {
        let inner = &filter[2..filter.len() - 1];
        return split_clauses(inner)
            .iter()
            .any(|f| matches_filter(entry, f));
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
        return match_key_val(entry, key.trim(), val.trim());
    }
    true
}

fn split_clauses(s: &str) -> Vec<String> {
    let mut clauses = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (i, c) in s.char_indices() {
        match c {
            '(' => {
                if depth == 0 {
                    start = i;
                }
                depth += 1;
            }
            ')' => {
                if depth > 0 {
                    depth -= 1;
                    if depth == 0 {
                        clauses.push(s[start..=i].to_string());
                    }
                }
            }
            _ => {}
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

pub fn parse_saved_queries_xml(input: &str) -> Result<Vec<SavedQuery>, String> {
    let mut queries = Vec::new();
    let mut folder_stack: Vec<String> = Vec::new();
    let mut text = String::new();
    let mut current_id: Option<String> = None;
    let mut current_name: Option<String> = None;
    let mut current_desc: Option<String> = None;
    let mut current_filter: Option<String> = None;
    let mut current_root: Option<ObjectId> = None;
    let mut current_include: Option<bool> = None;
    let mut in_query = false;
    let mut in_tag = false;
    let mut tag_name = String::new();
    let mut saw_closing_savedqueries = false;
    let mut open_tags: Vec<String> = Vec::new();

    fn push_text(dst: &mut Option<String>, text: &str) {
        if let Some(d) = dst.as_mut() {
            d.push_str(text);
        }
    }

    for ch in input.chars() {
        match ch {
            '<' => {
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    push_text(&mut current_id, trimmed);
                    push_text(&mut current_name, trimmed);
                    push_text(&mut current_desc, trimmed);
                    push_text(&mut current_filter, trimmed);
                    if let Some(root) = current_root.as_mut() {
                        root.0.push_str(trimmed);
                    }
                    if let Some(include) = current_include.as_mut() {
                        *include = trimmed.eq_ignore_ascii_case("true");
                    }
                }
                text.clear();
                in_tag = true;
                tag_name.clear();
            }
            '>' => {
                let tag = tag_name.trim().to_lowercase();
                if tag == "/savedqueries" || tag == "savedqueries/" {
                    saw_closing_savedqueries = true;
                    open_tags.retain(|t| t != "savedqueries");
                } else if tag == "/folder" {
                    folder_stack.pop();
                    open_tags.retain(|t| t != "folder");
                } else if tag == "/query" {
                    if in_query {
                        queries.push(SavedQuery {
                            id: current_id.take().unwrap_or_default(),
                            name: current_name.take().unwrap_or_default(),
                            description: current_desc.take().unwrap_or_default(),
                            root_container: current_root
                                .take()
                                .unwrap_or_else(|| ObjectId::new("")),
                            include_subcontainers: current_include.take().unwrap_or(false),
                            ldap_filter: current_filter.take().unwrap_or_default(),
                            folder: if folder_stack.is_empty() {
                                None
                            } else {
                                Some(folder_stack.join("/"))
                            },
                        });
                        in_query = false;
                    }
                    open_tags.retain(|t| t != "query");
                } else if tag.starts_with("folder") && !tag.starts_with("/folder") {
                    let name = tag.strip_prefix("folder").map(|s| s.trim()).unwrap_or("");
                    let name = name
                        .strip_prefix("name=")
                        .map(|s| s.trim_matches('"').trim_matches('\''))
                        .unwrap_or("");
                    folder_stack.push(name.to_string());
                    open_tags.push("folder".to_string());
                } else if tag == "query" {
                    current_id = None;
                    current_name = None;
                    current_desc = None;
                    current_filter = None;
                    current_root = None;
                    current_include = None;
                    in_query = true;
                    open_tags.push("query".to_string());
                } else if tag == "id" {
                    current_id = Some(String::new());
                    open_tags.push("id".to_string());
                } else if tag == "name" {
                    current_name = Some(String::new());
                    open_tags.push("name".to_string());
                } else if tag == "description" {
                    current_desc = Some(String::new());
                    open_tags.push("description".to_string());
                } else if tag == "filter" {
                    current_filter = Some(String::new());
                    open_tags.push("filter".to_string());
                } else if tag == "rootcontainer" {
                    current_root = Some(ObjectId::new(""));
                    open_tags.push("rootcontainer".to_string());
                } else if tag == "includesubcontainers" {
                    current_include = Some(false);
                    open_tags.push("includesubcontainers".to_string());
                } else if tag == "/id" {
                    current_id = None;
                    open_tags.retain(|t| t != "id");
                } else if tag == "/name" {
                    current_name = None;
                    open_tags.retain(|t| t != "name");
                } else if tag == "/description" {
                    current_desc = None;
                    open_tags.retain(|t| t != "description");
                } else if tag == "/filter" {
                    current_filter = None;
                    open_tags.retain(|t| t != "filter");
                } else if tag == "/rootcontainer" {
                    current_root = None;
                    open_tags.retain(|t| t != "rootcontainer");
                } else if tag == "/includesubcontainers" {
                    current_include = None;
                    open_tags.retain(|t| t != "includesubcontainers");
                }
                text.clear();
                in_tag = false;
            }
            _ => {
                if in_tag {
                    tag_name.push(ch);
                } else {
                    text.push(ch);
                }
            }
        }
    }

    if !open_tags.is_empty() {
        return Err("unclosed XML tag".to_string());
    }
    if !saw_closing_savedqueries
        && !input.trim().is_empty()
        && !input.trim().starts_with("<SavedQueries")
    {
        return Err("missing </SavedQueries>".to_string());
    }
    Ok(queries)
}

pub fn write_saved_queries_xml(queries: &[SavedQuery]) -> String {
    let mut out = String::from("<SavedQueries>");
    for q in queries {
        if let Some(folder) = &q.folder {
            out.push_str("<Folder name=\"");
            out.push_str(&escape_xml(folder));
            out.push_str("\">");
        }
        out.push_str("<Query>");
        out.push_str("<Id>");
        out.push_str(&escape_xml(&q.id));
        out.push_str("</Id>");
        out.push_str("<Name>");
        out.push_str(&escape_xml(&q.name));
        out.push_str("</Name>");
        out.push_str("<Description>");
        out.push_str(&escape_xml(&q.description));
        out.push_str("</Description>");
        out.push_str("<Filter>");
        out.push_str(&escape_xml(&q.ldap_filter));
        out.push_str("</Filter>");
        out.push_str("<RootContainer>");
        out.push_str(&escape_xml(&q.root_container.as_str()));
        out.push_str("</RootContainer>");
        out.push_str("<IncludeSubcontainers>");
        out.push_str(if q.include_subcontainers {
            "true"
        } else {
            "false"
        });
        out.push_str("</IncludeSubcontainers>");
        out.push_str("</Query>");
        if q.folder.is_some() {
            out.push_str("</Folder>");
        }
    }
    out.push_str("</SavedQueries>");
    out
}

pub fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn update_saved_query(
    queries: &mut Vec<SavedQuery>,
    id: &str,
    name: Option<&str>,
    description: Option<&str>,
    filter: Option<&str>,
    folder: Option<Option<&str>>,
) -> Result<(), String> {
    if let Some(q) = queries.iter_mut().find(|q| q.id == id) {
        if let Some(n) = name {
            q.name = n.to_string();
        }
        if let Some(d) = description {
            q.description = d.to_string();
        }
        if let Some(f) = filter {
            q.ldap_filter = f.to_string();
        }
        if let Some(f) = folder {
            q.folder = f.map(|s| s.to_string());
        }
        Ok(())
    } else {
        Err("SavedQuery not found".to_string())
    }
}

pub fn delete_saved_query(queries: &mut Vec<SavedQuery>, id: &str) -> Result<(), String> {
    queries.retain(|q| q.id != id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_filter_value_preserves_cyrillic_and_escapes_specials() {
        let input = "имя (test)*\\value\u{0000}end";
        let escaped = escape_filter_value(input);
        assert!(escaped.contains("имя "));
        assert!(escaped.contains("test"));
        assert!(escaped.contains("value"));
        assert!(escaped.contains("end"));
        assert!(escaped.contains("\\28"));
        assert!(escaped.contains("\\29"));
        assert!(escaped.contains("\\2A"));
        assert!(escaped.contains("\\5C"));
        assert!(escaped.contains("\\00"));
        assert!(!escaped.contains('('));
        assert!(!escaped.contains(')'));
        assert!(!escaped.contains('*'));
        assert!(!escaped.contains('\u{0000}'));
        assert!(escaped.contains('\\'));
    }

    #[test]
    fn escape_filter_value_roundtrips_plain_text() {
        assert_eq!(escape_filter_value("hello world"), "hello world");
        assert_eq!(escape_filter_value("Веточка"), "Веточка");
    }

    #[test]
    fn validate_ldap_filter_rejects_unbalanced_open() {
        assert!(validate_ldap_filter("(objectClass=user").is_err());
    }

    #[test]
    fn validate_ldap_filter_rejects_unbalanced_close() {
        assert!(validate_ldap_filter("(objectClass=user))").is_err());
    }

    #[test]
    fn validate_ldap_filter_rejects_empty() {
        assert!(validate_ldap_filter("").is_err());
        assert!(validate_ldap_filter("   ").is_err());
    }

    #[test]
    fn validate_ldap_filter_accepts_simple_and_compound() {
        assert!(validate_ldap_filter("(objectClass=*)").is_ok());
        assert!(validate_ldap_filter("(&(objectClass=user)(name=O*))").is_ok());
    }

    #[test]
    fn validate_ldap_filter_rejects_dangling_operator() {
        assert!(validate_ldap_filter("&(objectClass=user)").is_err());
        assert!(validate_ldap_filter("|(objectClass=user)").is_err());
        assert!(validate_ldap_filter("!(objectClass=user)").is_err());
    }
}

pub fn escape_filter_value(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '(' | ')' | '*' | '\\' => {
                out.push('\\');
                out.push_str(&format!("{:02X}", ch as u32));
            }
            '\u{0000}' => {
                out.push_str("\\00");
            }
            _ => out.push(ch),
        }
    }
    out
}

pub fn validate_ldap_filter(s: &str) -> Result<(), String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("LDAP filter must not be empty".to_string());
    }
    let mut depth = 0i32;
    let mut i = 0usize;
    while i < s.len() {
        let ch = s[i..].chars().next().unwrap();
        match ch {
            '(' => {
                depth += 1;
                i += ch.len_utf8();
            }
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return Err("unbalanced parentheses in LDAP filter".to_string());
                }
                i += ch.len_utf8();
            }
            '&' | '|' | '!' => {
                if depth == 0 {
                    return Err("dangling operator in LDAP filter".to_string());
                }
                i += ch.len_utf8();
            }
            _ => {
                i += ch.len_utf8();
            }
        }
    }
    if depth != 0 {
        return Err("unbalanced parentheses in LDAP filter".to_string());
    }
    Ok(())
}
