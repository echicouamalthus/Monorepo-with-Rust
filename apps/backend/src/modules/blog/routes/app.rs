use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::modules::blog::controllers::{articles, authors, categories, images, posts, publication, tags};
use crate::modules::core::routing;

/// Zone admin : `/admin/blog/…`. Zone app : la lecture, pour les connectés.
pub fn routes(route: &mut Router) {
    routing::admin(route, |route| {
        route.prefix("/blog").group(|route| {
            resource!(posts).except([Action::Show]);
            route.post("/posts/{post}/publication", publication::store);
            route.delete("/posts/{post}/publication", publication::destroy);
            route.post("/images", images::store);
            resource!(categories::{index, store, destroy});
            resource!(tags::{index, store, destroy});
            resource!(authors).except([Action::Show]);
        });
    });

    route.get("/blog", articles::index);
    route.get("/blog/{post:slug}", articles::show);
}
