use crate::modules::blog::models::{Author, Category, Tag};
use crate::modules::blog::policies::PostPolicy;

#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(PostPolicy::create))]
pub struct StorePost {
    #[validate(
        required.message("core.validation.required"),
        max_length(200).message("core.validation.max_length?max=:max"),
        label = "titre"
    )]
    pub title: String,
    #[validate(max_length(500).message("core.validation.max_length?max=:max"), label = "résumé")]
    pub summary: Option<String>,
    /// HTML de l'éditeur, nettoyé par l'action.
    #[validate(
        required.message("core.validation.required"),
        max_length(100000).message("core.validation.max_length?max=:max"),
        label = "contenu"
    )]
    pub content: String,
    /// Vide : le profil d'auteur du compte connecté.
    #[validate(
        exists(Author::id).message("core.validation.exists"),
        invalid = "core.validation.exists",
        label = "auteur"
    )]
    #[specta(type = Option<specta_typescript::Number>)]
    pub author_id: Option<u64>,
    #[validate(
        exists(Category::id).message("core.validation.exists"),
        invalid = "core.validation.exists",
        label = "catégorie"
    )]
    #[specta(type = Option<specta_typescript::Number>)]
    pub category_id: Option<u64>,
    #[serde(default)]
    #[validate(
        bail,
        max_items(20).message("core.validation.max_items?max=:max"),
        each(exists(Tag::id).message("core.validation.exists")),
        invalid = "blog.post.tags_invalid",
        label = "tags"
    )]
    #[specta(type = Vec<specta_typescript::Number>)]
    pub tag_ids: Vec<u64>,
    /// Chemin rendu par `POST /admin/blog/images` (ex. `blog/abc.png`).
    #[validate(max_length(255).message("blog.image.path_too_long"), label = "image de couverture")]
    pub cover_path: Option<String>,
}

#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(PostPolicy::update, route("post")))]
pub struct UpdatePost {
    #[validate(
        required.message("core.validation.required"),
        max_length(200).message("core.validation.max_length?max=:max"),
        label = "titre"
    )]
    pub title: String,
    #[validate(max_length(500).message("core.validation.max_length?max=:max"), label = "résumé")]
    pub summary: Option<String>,
    /// HTML de l'éditeur, nettoyé par l'action.
    #[validate(
        required.message("core.validation.required"),
        max_length(100000).message("core.validation.max_length?max=:max"),
        label = "contenu"
    )]
    pub content: String,
    /// Vide : le profil d'auteur du compte connecté.
    #[validate(
        exists(Author::id).message("core.validation.exists"),
        invalid = "core.validation.exists",
        label = "auteur"
    )]
    #[specta(type = Option<specta_typescript::Number>)]
    pub author_id: Option<u64>,
    #[validate(
        exists(Category::id).message("core.validation.exists"),
        invalid = "core.validation.exists",
        label = "catégorie"
    )]
    #[specta(type = Option<specta_typescript::Number>)]
    pub category_id: Option<u64>,
    #[serde(default)]
    #[validate(
        bail,
        max_items(20).message("core.validation.max_items?max=:max"),
        each(exists(Tag::id).message("core.validation.exists")),
        invalid = "blog.post.tags_invalid",
        label = "tags"
    )]
    #[specta(type = Vec<specta_typescript::Number>)]
    pub tag_ids: Vec<u64>,
    /// Chemin rendu par `POST /admin/blog/images` (ex. `blog/abc.png`).
    #[validate(max_length(255).message("blog.image.path_too_long"), label = "image de couverture")]
    pub cover_path: Option<String>,
}

/// `GET /admin/blog/posts?search=...&status=all|draft|published&page=...`
#[laravel::query]
#[derive(specta::Type)]
pub struct PostFilters {
    #[validate(max_length(100).message("core.validation.max_length?max=:max"))]
    pub search: Option<String>,
    #[validate(one_of("all", "draft", "published").message("core.validation.one_of"))]
    pub status: Option<String>,
}
