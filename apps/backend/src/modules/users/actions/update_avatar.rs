//! La photo de profil d'un compte : la remplacer ou la retirer (retour aux initiales).

use laravel::http::UploadedFile;
use laravel::model::update;
use laravel::storage;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;

pub const AVATAR_DIR: &str = "avatars";

/// Range la nouvelle photo sous un nom aléatoire, puis efface l'ancienne.
pub async fn store(target: &mut User, photo: UploadedFile, origin: &Origin) -> laravel::Result<()> {
    let path = photo.store(AVATAR_DIR).disk("public").await?;
    let previous = target.avatar_path.clone();
    update!(target {
        avatar_path: Some(path)
    })
    .await?;
    forget(previous).await;
    origin
        .entry("user.avatar_updated")
        .target("user", target.id)
        .record()
        .await
}

pub async fn remove(target: &mut User, origin: &Origin) -> laravel::Result<()> {
    let previous = target.avatar_path.clone();
    if previous.is_none() {
        return Ok(());
    }
    update!(target {
        avatar_path: None::<String>
    })
    .await?;
    forget(previous).await;
    origin
        .entry("user.avatar_removed")
        .target("user", target.id)
        .record()
        .await
}

/// Un fichier déjà absent n'empêche rien : le compte ne le désigne plus.
async fn forget(path: Option<String>) {
    if let Some(path) = path
        && let Ok(disk) = storage::disk("public")
    {
        let _ = disk.delete(&path).await;
    }
}

/// L'adresse publique d'une photo rangée (`/storage/avatars/….jpg`).
pub fn url(path: Option<&str>) -> Option<String> {
    path.map(|path| format!("/storage/{path}"))
}
