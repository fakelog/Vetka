use crate::domain::security::SecurityDescriptor;

pub fn render_owner_tab(sd: &SecurityDescriptor) -> String {
    format!("Owner: {}", sd.owner)
}

pub fn render_dacl_tab(sd: &SecurityDescriptor) -> Vec<String> {
    sd.dacl
        .iter()
        .map(|ace| format!("{} {} {}", ace.trustee, ace.access_mask, ace.inherited))
        .collect()
}

pub fn render_sacl_tab(sd: &SecurityDescriptor) -> Vec<String> {
    sd.sacl
        .iter()
        .map(|ace| format!("{} {} {}", ace.trustee, ace.access_mask, ace.inherited))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_tab_shows_owner() {
        let sd = SecurityDescriptor::default();
        assert!(render_owner_tab(&sd).contains("Domain Admins"));
    }

    #[test]
    fn dacl_tab_lists_aces() {
        let sd = SecurityDescriptor::default();
        let lines = render_dacl_tab(&sd);
        assert_eq!(lines.len(), 4);
    }

    #[test]
    fn sacl_tab_empty_by_default() {
        let sd = SecurityDescriptor::default();
        assert!(render_sacl_tab(&sd).is_empty());
    }
}
