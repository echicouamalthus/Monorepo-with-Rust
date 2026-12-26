use laravel::console::{Console, command};

use crate::bootstrap::contracts;

/// Génère `packages/contracts/src/generated.ts` depuis les contrats Rust des modules.
#[command("contracts:export")]
pub async fn export_contracts(console: &mut Console) -> laravel::Result<()> {
    let typescript = contracts::all().typescript()?;
    let path = contracts::path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, typescript)?;
    console.success(format!("Contrats écrits dans {}", path.display()));
    Ok(())
}
