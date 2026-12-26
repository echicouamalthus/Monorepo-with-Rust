use laravel::pagination::Paginator;

use crate::modules::blog::contracts::{Article, ArticleAuthor, EditedPost, PostAbilities, PostCard, PostRow};
use crate::modules::blog::models::Post;
use crate::modules::blog::policies::BlogRights;
use crate::modules::core::contracts::PageOf;

/// Une ligne de la liste admin (`author` et `category` chargés), avec ce que l'utilisateur peut y faire.
pub fn to_list(post: &Post, rights: &BlogRights) -> PostRow {
    PostRow {
        id: post.id,
        title: post.title.clone(),
        slug: post.slug.clone(),
        author: post.author.name.clone(),
        category: post.category.as_ref().map(|category| category.name.clone()),
        published_at: post.published_at,
        updated_at: post.updated_at,
        can: PostAbilities {
            update: rights.update(post).allowed(),
            publish: rights.publish,
            delete: rights.delete,
        },
    }
}

pub fn to_page(posts: &Paginator<Post>, rights: &BlogRights) -> PageOf<PostRow> {
    PageOf::new(posts, |post| to_list(post, rights))
}

/// Le formulaire d'édition (`tags` chargé).
pub fn to_edit(post: &Post) -> EditedPost {
    EditedPost {
        id: post.id,
        title: post.title.clone(),
        slug: post.slug.clone(),
        summary: post.summary.clone(),
        content: post.content.clone(),
        author_id: post.author_id,
        category_id: post.category_id,
        tag_ids: post.tags.iter().map(|tag| tag.id).collect(),
        cover_path: post.cover_path.clone(),
        cover_url: post.cover_url(),
        published_at: post.published_at,
    }
}

/// Une carte de la liste publique (`author` et `category` chargés).
pub fn to_card(post: &Post) -> PostCard {
    PostCard {
        title: post.title.clone(),
        slug: post.slug.clone(),
        summary: post.summary.clone(),
        cover_url: post.cover_url(),
        author: post.author.name.clone(),
        category: post.category.as_ref().map(|category| category.name.clone()),
        published_at: post.published_at,
    }
}

pub fn to_cards(posts: &Paginator<Post>) -> PageOf<PostCard> {
    PageOf::new(posts, to_card)
}

/// La page d'un article (`author`, `category` et `tags` chargés). `content` est déjà nettoyé.
pub fn to_show(post: &Post) -> Article {
    Article {
        title: post.title.clone(),
        summary: post.summary.clone(),
        content: post.content.clone(),
        cover_url: post.cover_url(),
        author: ArticleAuthor {
            name: post.author.name.clone(),
            bio: post.author.bio.clone(),
        },
        category: post.category.as_ref().map(|category| category.name.clone()),
        tags: post.tags.iter().map(|tag| tag.name.clone()).collect(),
        published_at: post.published_at,
    }
}
