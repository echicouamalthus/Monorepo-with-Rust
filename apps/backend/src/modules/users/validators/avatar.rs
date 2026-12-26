//! La photo de profil (S21) : format détecté par le contenu, 2 Mo au plus (SEC-12).

use laravel::http::UploadedFile;

use crate::modules::users::policies::UserPolicy;

#[laravel::input]
#[validate(authorize(UserPolicy::update, route("user")))]
pub struct UpdateAvatar {
    #[validate(
        required.message("users.avatar.required"),
        mimes("jpg", "png", "webp").message("users.avatar.bad_format"),
        max_kilobytes(2048).message("users.avatar.too_heavy?max=2"),
        label = "photo"
    )]
    pub photo: UploadedFile,
}

/// S60 : sa propre photo.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateOwnAvatar {
    #[validate(
        required.message("users.avatar.required"),
        mimes("jpg", "png", "webp").message("users.avatar.bad_format"),
        max_kilobytes(2048).message("users.avatar.too_heavy?max=2"),
        label = "photo"
    )]
    pub photo: UploadedFile,
}
