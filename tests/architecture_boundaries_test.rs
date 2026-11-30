use std::{
    fs,
    path::{Path, PathBuf},
};

const LEGACY_UI_IMPORTS: &[&str] = &[
    "ui/dialogs/actions.rs",
    "ui/dialogs/find.rs",
    "ui/dialogs/wizards.rs",
    "ui/directory.rs",
    "ui/properties/computer.rs",
    "ui/properties/group.rs",
    "ui/properties/mod.rs",
    "ui/properties/editor.rs",
    "ui/properties/multi.rs",
    "ui/properties/ou.rs",
    "ui/properties/resource.rs",
    "ui/properties/user.rs",
];

#[test]
fn architecture_layer_dependencies_stay_inward() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for (layer, forbidden) in [
        (
            "domain",
            &[
                "app",
                "infra",
                "ui",
                "directory",
                "directory_contracts",
                "bootstrap",
            ][..],
        ),
        (
            "app",
            &[
                "infra",
                "ui",
                "directory",
                "directory_contracts",
                "bootstrap",
            ][..],
        ),
        ("infra", &["ui", "directory", "bootstrap"][..]),
        ("ui", &["domain", "infra"][..]),
    ] {
        for path in rust_files(&src.join(layer)) {
            if path.file_name().is_some_and(|name| name == "tests.rs") {
                continue;
            }
            let name = path
                .strip_prefix(&src)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let source = fs::read_to_string(&path).unwrap();
            let source = source
                .split_once("\n#[cfg(test)]\nmod tests")
                .map_or(source.as_str(), |(production, _)| production);
            let compact: String = source.chars().filter(|c| !c.is_whitespace()).collect();
            for module in forbidden {
                assert!(
                    !references_module(&compact, "crate", module),
                    "{name} depends on {module}",
                );
            }
            if layer == "ui" {
                assert!(
                    !references_module(&compact, "crate", "directory")
                        || LEGACY_UI_IMPORTS.contains(&name.as_str()),
                    "{name} adds a legacy directory dependency",
                );
                assert!(
                    !compact.contains("DemoDirectory"),
                    "{name} imports or names the concrete demo provider",
                );
                assert!(
                    name == "ui/mod.rs"
                        || !references_module(&compact, "crate", "directory_contracts"),
                    "{name} bypasses the compatibility facade",
                );
            } else {
                assert!(!source.contains("slint::"), "{name} depends on Slint");
            }
            if matches!(layer, "domain" | "app") {
                assert!(
                    !["fs", "net", "os", "process"]
                        .iter()
                        .any(|dependency| references_module(&compact, "std", dependency)),
                    "{name} directly uses infrastructure",
                );
            }
        }
    }
}

fn references_module(source: &str, namespace: &str, module: &str) -> bool {
    let prefix = format!("{namespace}::");
    let grouped = format!("{prefix}{{");
    if source.contains(&format!("{prefix}{module}::"))
        || source.contains(&format!("{prefix}{module};"))
    {
        return true;
    }

    source.split(&grouped).skip(1).any(|group| {
        let group = group.split(';').next().unwrap_or_default();
        let member = format!(",{group}");
        member.contains(&format!(",{module},"))
            || member.contains(&format!(",{module}::"))
            || member.contains(&format!(",{module}}}"))
    })
}

fn rust_files(root: &Path) -> Vec<PathBuf> {
    let mut pending = vec![root.to_path_buf()];
    let mut sources = Vec::new();
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            pending.extend(
                fs::read_dir(&path)
                    .unwrap()
                    .map(|entry| entry.unwrap().path()),
            );
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            sources.push(path);
        }
    }
    sources
}
