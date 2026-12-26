//! S26 : le fichier CSV d'utilisateurs (D-057, SEC-12 : type et taille vérifiés ici, chaque
//! ligne ensuite par `users::imports`).

use laravel::http::UploadedFile;

use crate::modules::users::policies::UserPolicy;

/// L'aperçu : le fichier choisi, lu sans rien créer.
#[laravel::input]
#[validate(authorize(UserPolicy::import))]
pub struct PreviewImport {
    #[validate(
        required.message("users.import.file_required"),
        extensions("csv").message("users.import.bad_format"),
        max_kilobytes(2048).message("users.import.too_heavy?max=2"),
        label = "fichier"
    )]
    pub file: UploadedFile,
}

/// L'import : le même fichier, et ce que reçoit chaque ligne prête.
#[laravel::input]
#[validate(authorize(UserPolicy::import))]
pub struct ImportUsers {
    #[validate(
        required.message("users.import.file_required"),
        extensions("csv").message("users.import.bad_format"),
        max_kilobytes(2048).message("users.import.too_heavy?max=2"),
        label = "fichier"
    )]
    pub file: UploadedFile,
    #[validate(
        required.message("core.validation.required"),
        one_of("invite", "silent").message("core.validation.one_of")
    )]
    pub mode: String,
}
