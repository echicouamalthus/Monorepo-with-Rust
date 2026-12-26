use crate::modules::auth::User;
use crate::modules::blog::models::Author;
use crate::modules::blog::policies::AuthorPolicy;

#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(AuthorPolicy::manage))]
pub struct StoreAuthor {
    #[validate(
        required.message("core.validation.required"),
        max_length(150).message("core.validation.max_length?max=:max"),
        label = "nom"
    )]
    pub name: String,
    #[validate(max_length(2000).message("core.validation.max_length?max=:max"), label = "biographie")]
    pub bio: Option<String>,
    /// Vide : auteur invité, sans compte.
    #[validate(
        bail,
        exists(User::id).message("core.validation.exists"),
        unique(Author::user_id).message("blog.author.user_taken"),
        invalid = "core.validation.exists",
        label = "compte"
    )]
    #[specta(type = Option<specta_typescript::Number>)]
    pub user_id: Option<u64>,
}

#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(AuthorPolicy::update, route("author")))]
pub struct UpdateAuthor {
    #[validate(
        required.message("core.validation.required"),
        max_length(150).message("core.validation.max_length?max=:max"),
        label = "nom"
    )]
    pub name: String,
    #[validate(max_length(2000).message("core.validation.max_length?max=:max"), label = "biographie")]
    pub bio: Option<String>,
    #[validate(
        bail,
        exists(User::id).message("core.validation.exists"),
        unique(Author::user_id, ignore = route("author")).message("blog.author.user_taken"),
        invalid = "core.validation.exists",
        label = "compte"
    )]
    #[specta(type = Option<specta_typescript::Number>)]
    pub user_id: Option<u64>,
}
