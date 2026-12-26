use laravel::prelude::*;

use crate::modules::blog::actions::store_image;
use crate::modules::blog::contracts::UploadedImage;
use crate::modules::blog::validators::UploadImage;

/// `POST /admin/blog/images` (multipart, appelé par `fetch`) → `{ path, url }`.
pub async fn store(Valid(input): Valid<UploadImage>) -> laravel::Result<Json<UploadedImage>> {
    let path = store_image::handle(input).await?;

    Ok(Json(UploadedImage {
        url: format!("/storage/{path}"),
        path,
    }))
}
