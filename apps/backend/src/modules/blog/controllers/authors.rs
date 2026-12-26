use laravel::inertia::Page;
use laravel::prelude::*;

use crate::modules::auth::User;
use crate::modules::blog::actions::{create_author, delete_author, update_author};
use crate::modules::blog::contracts::{AuthorsCreateProps, AuthorsEditProps, AuthorsIndexProps, LinkedAccount};
use crate::modules::blog::models::Author;
use crate::modules::blog::policies::AuthorPolicy;
use crate::modules::blog::transformers::taxonomy_transformer;
use crate::modules::blog::validators::{StoreAuthor, UpdateAuthor};
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;

const INDEX: &str = "/admin/blog/authors";

/// `GET /admin/blog/authors`
pub async fn index(Authenticated(me): Authenticated<User>) -> laravel::Result<Page> {
    me.authorize(AuthorPolicy::manage, ()).await?;

    let authors = Author::query()
        .with(Author::user)
        .with_count(Author::posts)
        .order_by(Author::name.asc())
        .get()
        .await?;

    Ok(contracts::render(AuthorsIndexProps {
        authors: authors.iter().map(taxonomy_transformer::author_list).collect(),
    }))
}

/// `GET /admin/blog/authors/create`
pub async fn create(Authenticated(me): Authenticated<User>) -> laravel::Result<Page> {
    me.authorize(AuthorPolicy::manage, ()).await?;

    Ok(contracts::render(AuthorsCreateProps {
        users: user_options().await?,
    }))
}

/// `POST /admin/blog/authors`
pub async fn store(Valid(input): Valid<StoreAuthor>) -> laravel::Result<Redirect> {
    let author = create_author::handle(input).await?;

    Ok(Redirect::to(INDEX).with("status", message("blog.author.created", &[("name", &author.name)])))
}

/// `GET /admin/blog/authors/{author}/edit`
pub async fn edit(Authenticated(me): Authenticated<User>, author: Author) -> laravel::Result<Page> {
    me.authorize(AuthorPolicy::update, &author).await?;

    Ok(contracts::render(AuthorsEditProps {
        author: taxonomy_transformer::author_edit(&author),
        users: user_options().await?,
    }))
}

/// `PUT /admin/blog/authors/{author}`
pub async fn update(mut author: Author, Valid(input): Valid<UpdateAuthor>) -> laravel::Result<Redirect> {
    update_author::handle(&mut author, input).await?;

    Ok(Redirect::to(INDEX).with("status", message("blog.author.updated", &[("name", &author.name)])))
}

/// `DELETE /admin/blog/authors/{author}`
pub async fn destroy(Authenticated(me): Authenticated<User>, author: Author) -> laravel::Result<Redirect> {
    me.authorize(AuthorPolicy::delete, &author).await?;

    let name = author.name.clone();
    delete_author::handle(author).await?;

    Ok(Redirect::to(INDEX).with("status", message("blog.author.deleted", &[("name", &name)])))
}

/// Les comptes qu'on peut relier à un auteur.
async fn user_options() -> laravel::Result<Vec<LinkedAccount>> {
    let users = User::query().order_by(User::name.asc()).get().await?;
    Ok(users.iter().map(taxonomy_transformer::account).collect())
}
