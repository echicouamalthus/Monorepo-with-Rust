use crate::modules::blog::content::IMAGE_DIR;
use crate::modules::blog::validators::UploadImage;

/// Range l'image sur le disque `public` sous un nom aléatoire ; rend son chemin (`blog/….png`).
pub async fn handle(input: UploadImage) -> laravel::Result<String> {
    input.image.store(IMAGE_DIR).disk("public").await
}
