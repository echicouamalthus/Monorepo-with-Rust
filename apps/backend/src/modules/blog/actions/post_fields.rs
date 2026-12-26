//! Les règles communes à la création et à la modification d'un article.

use laravel::validation::invalid;

use crate::modules::auth::User;
use crate::modules::blog::content;
use crate::modules::blog::models::Author;
use crate::modules::blog::policies::BlogRights;

/// L'auteur qui signe : celui choisi par un éditeur, sinon le profil du compte connecté.
pub async fn author_for(me: &User, chosen: Option<u64>) -> laravel::Result<u64> {
    let rights = BlogRights::of(me).await?;
    match (chosen, rights.author_id) {
        (Some(id), _) if rights.publish => Ok(id),
        (Some(id), Some(mine)) if id == mine => Ok(id),
        (Some(_), _) => invalid!(author_id => "blog.post.author_forbidden"),
        (None, Some(mine)) => Ok(mine),
        (None, None) => match Author::of(me).await? {
            Some(author) => Ok(author.id),
            None => {
                invalid!(author_id => "blog.post.no_author_profile")
            }
        },
    }
}

/// Le HTML nettoyé ; erreur si, une fois nettoyé, il ne reste rien.
pub fn clean_content(html: &str) -> laravel::Result<String> {
    let clean = content::sanitize(html);
    if content::is_blank(&clean) {
        invalid!(content => "core.validation.required");
    }
    Ok(clean)
}

/// Seul un chemin rendu par l'upload d'images est accepté.
pub fn cover_path(path: Option<String>) -> laravel::Result<Option<String>> {
    match path.filter(|path| !path.trim().is_empty()) {
        None => Ok(None),
        Some(path) if content::is_uploaded_image_path(&path) => Ok(Some(path)),
        Some(_) => invalid!(cover_path => "blog.post.cover_not_uploaded"),
    }
}
