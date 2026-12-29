//! Dépendances entre modules (l'équivalent du lint `DEPENDENCIES` du starter Adonis).
//! Un module ne peut importer que les modules listés ici ; `core` n'en importe aucun,
//! et aucun n'importe `bootstrap` (c'est `bootstrap` qui assemble les modules, pas l'inverse).
//! Chaque module a aussi ses trois fichiers de routes, `routes/{site,app,api}.rs` (D-095).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Module → modules qu'il a le droit d'importer (en plus de lui-même).
const DEPENDENCIES: &[(&str, &[&str])] = &[
    ("core", &[]),
    ("auth", &["core"]),
    ("settings", &["core", "auth"]),
    ("audit", &["core", "auth", "teams"]),
    ("users", &["core", "auth", "settings", "teams"]),
    ("teams", &["core", "auth"]),
    ("rbac", &["core", "auth", "users"]),
    ("blog", &["core", "auth"]),
];

fn rust_files(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
}

/// Les modules importés avec `crate::modules::<nom>`, la forme utilisée dans le projet.
fn imported_modules(source: &str) -> BTreeSet<String> {
    source
        .match_indices("crate::modules::")
        .filter_map(|(at, pattern)| {
            let name: String = source[at + pattern.len()..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            (!name.is_empty()).then_some(name)
        })
        .collect()
}

#[test]
fn modules_only_import_their_declared_dependencies() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/modules");
    let mut violations = Vec::new();

    for entry in fs::read_dir(&root).unwrap() {
        let dir = entry.unwrap().path();
        if !dir.is_dir() {
            continue;
        }
        let module = dir.file_name().unwrap().to_string_lossy().into_owned();
        let Some((_, allowed)) = DEPENDENCIES.iter().find(|(name, _)| *name == module) else {
            violations.push(format!(
                "module `{module}` absent de DEPENDENCIES (tests/bootstrap/architecture.rs)"
            ));
            continue;
        };

        let mut files = Vec::new();
        rust_files(&dir, &mut files);
        for file in files {
            let source = fs::read_to_string(&file).unwrap();
            if source.contains("crate::bootstrap") {
                violations.push(format!(
                    "{} importe `bootstrap`",
                    file.strip_prefix(&root).unwrap().display()
                ));
            }
            for imported in imported_modules(&source) {
                if imported != module && !allowed.contains(&imported.as_str()) {
                    violations.push(format!(
                        "{} importe `{imported}`",
                        file.strip_prefix(&root).unwrap().display()
                    ));
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "dépendances non déclarées :\n{}",
        violations.join("\n")
    );
}

/// D-095 : chaque module range ses routes dans `routes/`, avec exactement ces fichiers.
const ROUTE_FILES: &[&str] = &["api.rs", "app.rs", "mod.rs", "site.rs"];

#[test]
fn each_module_has_exactly_its_three_route_files() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/modules");
    let mut violations = Vec::new();

    for entry in fs::read_dir(&root).unwrap() {
        let dir = entry.unwrap().path();
        if !dir.is_dir() {
            continue;
        }
        let module = dir.file_name().unwrap().to_string_lossy().into_owned();
        if dir.join("routes.rs").exists() {
            violations.push(format!("{module} : `routes.rs` à remplacer par `routes/`"));
        }
        let Ok(entries) = fs::read_dir(dir.join("routes")) else {
            violations.push(format!("{module} : dossier `routes/` absent"));
            continue;
        };
        let mut found: Vec<String> = entries
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        found.sort();
        if found != ROUTE_FILES {
            violations.push(format!(
                "{module} : routes/ contient {found:?}, attendu {ROUTE_FILES:?}"
            ));
        }
    }

    assert!(
        violations.is_empty(),
        "fichiers de routes (D-095) :\n{}",
        violations.join("\n")
    );
}

#[test]
fn the_import_scanner_finds_module_names() {
    let found = imported_modules("use crate::modules::auth::User;\nuse crate::modules::core::{routing};");
    assert_eq!(found, BTreeSet::from(["auth".to_string(), "core".to_string()]));
}
