//! L'audit du blog (RG-18, CA-20), jusqu'à son retrait (D-098) : `post.*` pour les articles,
//! `taxonomy.updated` pour les catégories, les tags et les auteurs.

use laravel::prelude::*;
use serde_json::Value;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;

/// Écrit `code` sur la cible `kind`/`id`, avec ce qui a changé dans `after`.
pub async fn record(
    request: &Request,
    me: &User,
    code: &'static str,
    kind: &'static str,
    id: u64,
    after: Value,
) -> laravel::Result<()> {
    Origin::from_request(request, Some(me.id))
        .entry(code)
        .target(kind, id)
        .after(after)
        .record()
        .await
}
