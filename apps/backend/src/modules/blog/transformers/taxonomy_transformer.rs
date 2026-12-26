use crate::modules::auth::User;
use crate::modules::blog::contracts::{AuthorRow, Choice, EditedAuthor, LinkedAccount, Term, TermRow};
use crate::modules::blog::models::{Author, Category, Tag};

pub fn category(category: &Category) -> Term {
    Term {
        id: category.id,
        name: category.name.clone(),
        slug: category.slug.clone(),
    }
}

pub fn tag(tag: &Tag) -> Term {
    Term {
        id: tag.id,
        name: tag.name.clone(),
        slug: tag.slug.clone(),
    }
}

/// Une ligne de la liste des catégories (`with_count(posts)`).
pub fn category_row(category: &Category) -> TermRow {
    TermRow {
        id: category.id,
        name: category.name.clone(),
        slug: category.slug.clone(),
        posts_count: category.posts.count(),
    }
}

/// Une ligne de la liste des tags (`with_count(posts)`).
pub fn tag_row(tag: &Tag) -> TermRow {
    TermRow {
        id: tag.id,
        name: tag.name.clone(),
        slug: tag.slug.clone(),
        posts_count: tag.posts.count(),
    }
}

/// Pour les listes déroulantes.
pub fn author_option(author: &Author) -> Choice {
    Choice {
        id: author.id,
        name: author.name.clone(),
    }
}

pub fn account(user: &User) -> LinkedAccount {
    LinkedAccount {
        id: user.id,
        name: user.name.clone(),
        email: user.email.clone(),
    }
}

/// Une ligne de la liste des auteurs (`user` chargé, `with_count(posts)`).
pub fn author_list(author: &Author) -> AuthorRow {
    AuthorRow {
        id: author.id,
        name: author.name.clone(),
        slug: author.slug.clone(),
        user: author.user.as_ref().map(account),
        posts_count: author.posts.count(),
    }
}

pub fn author_edit(author: &Author) -> EditedAuthor {
    EditedAuthor {
        id: author.id,
        name: author.name.clone(),
        bio: author.bio.clone(),
        user_id: author.user_id,
    }
}
