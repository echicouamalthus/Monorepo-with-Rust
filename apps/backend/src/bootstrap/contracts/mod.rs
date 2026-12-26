use crate::modules;

/// Les contrats front ↔ back de tous les modules : la source de
/// `packages/contracts/src/generated.ts` (`laravel contracts:export`).
pub fn all() -> modules::core::contracts::Contracts {
    use super::middleware::{Flash, SharedProps};

    let mut contracts = modules::core::contracts::Contracts::default();
    modules::core::contracts::register(&mut contracts);
    modules::auth::contracts::register(&mut contracts);
    modules::users::contracts::register(&mut contracts);
    modules::teams::contracts::register(&mut contracts);
    modules::rbac::contracts::register(&mut contracts);
    modules::audit::contracts::register(&mut contracts);
    modules::blog::contracts::register(&mut contracts);
    contracts
        .add::<SharedProps>()
        .add::<Flash>()
        .capabilities(modules::capabilities());
    contracts
}

/// Où `contracts:export` écrit le TypeScript généré.
pub fn path() -> std::path::PathBuf {
    let monorepo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("apps/backend est dans le monorepo");
    ["packages", "contracts", "src", "generated.ts"]
        .iter()
        .fold(monorepo.to_path_buf(), |path, part| path.join(part))
}
