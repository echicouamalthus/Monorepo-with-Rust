use laravel::http::UploadedFile;

use crate::modules::blog::policies::PostPolicy;

/// `POST /admin/blog/images` : une image de couverture ou insérée dans le texte.
#[laravel::input]
#[validate(authorize(PostPolicy::create))]
pub struct UploadImage {
    #[validate(
        required.message("blog.image.required"),
        image.message("blog.image.invalid"),
        max_kilobytes(2048).message("blog.image.too_large"),
        label = "image"
    )]
    pub image: UploadedFile,
}
