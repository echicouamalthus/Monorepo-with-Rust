use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::modules::auth::User;
use crate::modules::blog::actions::create_taxonomy;
use crate::modules::blog::audit;
use crate::modules::blog::contracts::{TaxonomyKind, TaxonomyProps};
use crate::modules::blog::models::Tag;
use crate::modules::blog::policies::TaxonomyPolicy;
use crate::modules::blog::transformers::taxonomy_transformer;
use crate::modules::blog::validators::StoreTag;
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;

const INDEX: &str = "/admin/blog/tags";

/// `GET /admin/blog/tags`
pub async fn index(Authenticated(me): Authenticated<User>) -> laravel::Result<Page> {
    me.authorize(TaxonomyPolicy::manage, ()).await?;

    let tags = Tag::query()
        .with_count(Tag::posts)
        .order_by(Tag::name.asc())
        .get()
        .await?;
    Ok(contracts::render(TaxonomyProps {
        kind: TaxonomyKind::Tags,
        title: "blog.taxonomy.tags".into(),
        items: tags.iter().map(taxonomy_transformer::tag_row).collect(),
    }))
}

/// `POST /admin/blog/tags`
pub async fn store(Authenticated(me): Authenticated<User>, form: ValidRequest<StoreTag>) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let tag = create_taxonomy::tag(&input.name).await?;
    let after = json!({ "action": "created", "name": tag.name });
    audit::record(&request, &me, "taxonomy.updated", "tag", tag.id, after).await?;

    Ok(Redirect::to(INDEX).with("status", message("blog.tag.created", &[("name", &tag.name)])))
}

/// `DELETE /admin/blog/tags/{tag}` : le tag est retiré des articles.
pub async fn destroy(Authenticated(me): Authenticated<User>, tag: Tag, request: Request) -> laravel::Result<Redirect> {
    me.authorize(TaxonomyPolicy::manage, ()).await?;

    let (id, name) = (tag.id, tag.name.clone());
    tag.delete().await?;
    let after = json!({ "action": "deleted", "name": name });
    audit::record(&request, &me, "taxonomy.updated", "tag", id, after).await?;

    Ok(Redirect::to(INDEX).with("status", message("blog.tag.deleted", &[("name", &name)])))
}
