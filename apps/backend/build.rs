fn main() {
    // Les migrations sont embarquées depuis le dossier de chaque module.
    for module in ["core", "auth", "settings", "audit", "users", "teams", "rbac", "blog"] {
        println!("cargo::rerun-if-changed=src/modules/{module}/database/migrations");
    }
}
