//! Contrats du module `blog` (voir `core::contracts`).

use laravel::time::Timestamp;
use serde::Serialize;
use specta::Type;
use specta_typescript::Number;

use super::validators::{PostFilters, StoreAuthor, StoreCategory, StorePost, StoreTag, UpdateAuthor, UpdatePost};
use crate::modules::core::contracts::{Contracts, PageOf, PageProps};

/// Un choix dans une liste déroulante (auteur, compte…).
#[derive(Debug, Serialize, Type)]
pub struct Choice {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
}

/// Une catégorie ou un tag.
#[derive(Debug, Serialize, Type)]
pub struct Term {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub slug: String,
}

/// Ce que le formulaire d'article propose.
#[derive(Debug, Serialize, Type)]
pub struct PostFormOptions {
    pub authors: Vec<Choice>,
    pub categories: Vec<Term>,
    pub tags: Vec<Term>,
}

/// Ce que l'utilisateur peut faire sur une ligne (choix A : voir `BlogRights::update`).
#[derive(Debug, Serialize, Type)]
pub struct PostAbilities {
    pub update: bool,
    pub publish: bool,
    pub delete: bool,
}

#[derive(Debug, Serialize, Type)]
pub struct PostRow {
    #[specta(type = Number)]
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub author: String,
    pub category: Option<String>,
    #[specta(type = Option<String>)]
    pub published_at: Option<Timestamp>,
    #[specta(type = String)]
    pub updated_at: Timestamp,
    pub can: PostAbilities,
}

#[derive(Debug, Serialize, Type)]
pub struct EditedPost {
    #[specta(type = Number)]
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub summary: Option<String>,
    pub content: String,
    #[specta(type = Number)]
    pub author_id: u64,
    #[specta(type = Option<Number>)]
    pub category_id: Option<u64>,
    #[specta(type = Vec<Number>)]
    pub tag_ids: Vec<u64>,
    pub cover_path: Option<String>,
    pub cover_url: Option<String>,
    #[specta(type = Option<String>)]
    pub published_at: Option<Timestamp>,
}

/// Une carte de la liste publique.
#[derive(Debug, Serialize, Type)]
pub struct PostCard {
    pub title: String,
    pub slug: String,
    pub summary: Option<String>,
    pub cover_url: Option<String>,
    pub author: String,
    pub category: Option<String>,
    #[specta(type = Option<String>)]
    pub published_at: Option<Timestamp>,
}

#[derive(Debug, Serialize, Type)]
pub struct ArticleAuthor {
    pub name: String,
    pub bio: Option<String>,
}

/// La page d'un article. `content` est du HTML déjà nettoyé (`blog::content::sanitize`).
#[derive(Debug, Serialize, Type)]
pub struct Article {
    pub title: String,
    pub summary: Option<String>,
    pub content: String,
    pub cover_url: Option<String>,
    pub author: ArticleAuthor,
    pub category: Option<String>,
    pub tags: Vec<String>,
    #[specta(type = Option<String>)]
    pub published_at: Option<Timestamp>,
}

#[derive(Debug, Serialize, Type)]
pub struct TermRow {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub slug: String,
    #[specta(type = Number)]
    pub posts_count: u64,
}

#[derive(Debug, Serialize, Type)]
pub struct LinkedAccount {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub email: String,
}

#[derive(Debug, Serialize, Type)]
pub struct AuthorRow {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub user: Option<LinkedAccount>,
    #[specta(type = Number)]
    pub posts_count: u64,
}

#[derive(Debug, Serialize, Type)]
pub struct EditedAuthor {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub bio: Option<String>,
    #[specta(type = Option<Number>)]
    pub user_id: Option<u64>,
}

/// Réponse de `POST /admin/blog/images`.
#[derive(Debug, Serialize, Type)]
pub struct UploadedImage {
    /// À afficher : `/storage/blog/….png`.
    pub url: String,
    /// À renvoyer dans `cover_path` : `blog/….png`.
    pub path: String,
}

#[derive(Debug, Serialize, Type)]
pub struct PostsIndexProps {
    pub posts: PageOf<PostRow>,
    pub search: Option<String>,
    /// Le filtre choisi : une des valeurs de `status_options` (`all` par défaut).
    pub status: String,
    /// Les choix du filtre de statut, libellés en clés (aucune liste en dur dans le front, D-105).
    pub status_options: Vec<StatusOption>,
}

/// Un choix du filtre de statut des articles.
#[derive(Debug, Serialize, Type)]
pub struct StatusOption {
    pub value: String,
    pub label: String,
}

impl PageProps for PostsIndexProps {
    const COMPONENT: &'static str = "blog/posts/index";
}

#[derive(Debug, Serialize, Type)]
pub struct PostsCreateProps {
    pub options: PostFormOptions,
    /// Un éditeur peut signer pour un autre auteur.
    pub can_choose_author: bool,
}

impl PageProps for PostsCreateProps {
    const COMPONENT: &'static str = "blog/posts/create";
}

#[derive(Debug, Serialize, Type)]
pub struct PostsEditProps {
    pub post: EditedPost,
    pub options: PostFormOptions,
    pub can_choose_author: bool,
    pub can_publish: bool,
}

impl PageProps for PostsEditProps {
    const COMPONENT: &'static str = "blog/posts/edit";
}

#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum TaxonomyKind {
    Categories,
    Tags,
}

/// Catégories ou tags : un seul écran.
#[derive(Debug, Serialize, Type)]
pub struct TaxonomyProps {
    pub kind: TaxonomyKind,
    pub title: String,
    pub items: Vec<TermRow>,
}

impl PageProps for TaxonomyProps {
    const COMPONENT: &'static str = "blog/taxonomy";
}

#[derive(Debug, Serialize, Type)]
pub struct AuthorsIndexProps {
    pub authors: Vec<AuthorRow>,
}

impl PageProps for AuthorsIndexProps {
    const COMPONENT: &'static str = "blog/authors/index";
}

/// `users` : les comptes qu'on peut relier à un auteur.
#[derive(Debug, Serialize, Type)]
pub struct AuthorsCreateProps {
    pub users: Vec<LinkedAccount>,
}

impl PageProps for AuthorsCreateProps {
    const COMPONENT: &'static str = "blog/authors/create";
}

#[derive(Debug, Serialize, Type)]
pub struct AuthorsEditProps {
    pub author: EditedAuthor,
    pub users: Vec<LinkedAccount>,
}

impl PageProps for AuthorsEditProps {
    const COMPONENT: &'static str = "blog/authors/edit";
}

#[derive(Debug, Serialize, Type)]
pub struct ArticlesIndexProps {
    pub posts: PageOf<PostCard>,
}

impl PageProps for ArticlesIndexProps {
    const COMPONENT: &'static str = "blog/articles/index";
}

#[derive(Debug, Serialize, Type)]
pub struct ArticlesShowProps {
    pub post: Article,
}

impl PageProps for ArticlesShowProps {
    const COMPONENT: &'static str = "blog/articles/show";
}

pub fn register(contracts: &mut Contracts) {
    contracts
        .page::<PostsIndexProps>()
        .page::<PostsCreateProps>()
        .page::<PostsEditProps>()
        .page::<TaxonomyProps>()
        .page::<AuthorsIndexProps>()
        .page::<AuthorsCreateProps>()
        .page::<AuthorsEditProps>()
        .page::<ArticlesIndexProps>()
        .page::<ArticlesShowProps>()
        .add::<UploadedImage>()
        .add::<StorePost>()
        .add::<UpdatePost>()
        .add::<PostFilters>()
        .add::<StoreCategory>()
        .add::<StoreTag>()
        .add::<StoreAuthor>()
        .add::<UpdateAuthor>();
}
