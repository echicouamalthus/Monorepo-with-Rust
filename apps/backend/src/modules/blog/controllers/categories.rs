use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::modules::auth::User;
use crate::modules::blog::actions::create_taxonomy;
use crate::modules::blog::audit;
use crate::modules::blog::contracts::{TaxonomyKind, TaxonomyProps};
use crate::modules::blog::models::Category;
use crate::modules::blog::policies::TaxonomyPolicy;
use crate::modules::blog::transformers::taxonomy_transformer;
use crate::modules::blog::validators::StoreCategory;
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;

const INDEX: &str = "/admin/blog/categories";

/// `GET /admin/blog/categories`
pub async fn index(Authenticated(me): Authenticated<User>) -> laravel::Result<Page> {
    me.authorize(TaxonomyPolicy::manage, ()).await?;

    let categories = Category::query()
        .with_count(Category::posts)
        .order_by(Category::name.asc())
        .get()
        .await?;
    Ok(contracts::render(TaxonomyProps {
        kind: TaxonomyKind::Categories,
        title: "blog.taxonomy.categories".into(),
        items: categories.iter().map(taxonomy_transformer::category_row).collect(),
    }))
}

/// `POST /admin/blog/categories`
pub async fn store(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<StoreCategory>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let category = create_taxonomy::category(&input.name).await?;
    let after = json!({ "action": "created", "name": category.name });
    audit::record(&request, &me, "taxonomy.updated", "category", category.id, after).await?;

    Ok(Redirect::to(INDEX).with("status", message("blog.category.created", &[("name", &category.name)])))
}

/// `DELETE /admin/blog/categories/{category}` : ses articles n'ont plus de catégorie.
pub async fn destroy(
    Authenticated(me): Authenticated<User>,
    category: Category,
    request: Request,
) -> laravel::Result<Redirect> {
    me.authorize(TaxonomyPolicy::manage, ()).await?;

    let (id, name) = (category.id, category.name.clone());
    category.delete().await?;
    let after = json!({ "action": "deleted", "name": name });
    audit::record(&request, &me, "taxonomy.updated", "category", id, after).await?;

    Ok(Redirect::to(INDEX).with("status", message("blog.category.deleted", &[("name", &name)])))
}
