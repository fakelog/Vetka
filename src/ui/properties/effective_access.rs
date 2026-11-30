//! Effective-access renderer for Vetka M5 (B-owned).
//!
//! Renders `domain::security::EffectiveAccess` (the port result) as user-visible lines,
//! including the explicitly surfaced limitations (what cannot be computed
//! without a real DC).

use crate::domain::security::EffectiveAccess;

/// Render the effective-access result as display lines.
pub fn render_effective_access(access: &EffectiveAccess) -> Vec<String> {
    let mut lines = Vec::new();
    lines.push(format!("Trustee: {}", access.trustee));
    if access.permissions.is_empty() {
        lines.push("Нет вычисленных разрешений (No computed permissions)".into());
    } else {
        for permission in &access.permissions {
            lines.push(format!("Разрешение: {permission}"));
        }
    }
    for limitation in &access.limitations {
        lines.push(format!("Ограничение: {limitation}"));
    }
    lines
}

/// Render a result plus the count of surfaced limitations (for the tab header).
pub fn render_effective_access_summary(access: &EffectiveAccess) -> (Vec<String>, usize) {
    (render_effective_access(access), access.limitations.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn access_with(permissions: Vec<String>, limitations: Vec<String>) -> EffectiveAccess {
        EffectiveAccess {
            trustee: "demo_user".into(),
            permissions,
            limitations,
        }
    }

    #[test]
    fn renderer_surfaces_limitations() {
        let access = access_with(
            vec!["Чтение общих свойств (Read general properties)".into()],
            vec!["Требуется подключение к реальному DC".into()],
        );
        let lines = render_effective_access(&access);
        assert!(lines.iter().any(|l| l.contains("Ограничение:")));
        assert!(
            lines
                .iter()
                .any(|l| l.contains("Требуется подключение к реальному DC"))
        );
    }

    #[test]
    fn empty_permissions_rendered_as_none() {
        let access = access_with(Vec::new(), Vec::new());
        let lines = render_effective_access(&access);
        assert!(
            lines
                .iter()
                .any(|l| l.contains("Нет вычисленных разрешений"))
        );
        assert!(!lines.iter().any(|l| l.contains("Ограничение:")));
    }

    #[test]
    fn summary_counts_limitations() {
        let access = access_with(
            vec!["Полный доступ (Full Control)".into()],
            vec!["a".into(), "b".into()],
        );
        let (_, count) = render_effective_access_summary(&access);
        assert_eq!(count, 2);
    }

    #[test]
    fn owner_full_control_line_rendered() {
        let access = access_with(
            vec!["Полный доступ (Full Control)".into()],
            vec!["Требуется подключение к реальному DC".into()],
        );
        let lines = render_effective_access(&access);
        assert!(
            lines
                .iter()
                .any(|l| l.contains("Полный доступ (Full Control)"))
        );
    }
}
