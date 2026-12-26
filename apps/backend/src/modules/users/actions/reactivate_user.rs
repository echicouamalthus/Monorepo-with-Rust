use laravel::db;
use laravel::model::update;
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::users::models::{Deactivation, Suspension};

/// `suspended` ou `deactivated` → `active` (05 §7), bouton « Réactiver » du bandeau E21.
pub async fn handle(actor: &User, target: &mut User, origin: &Origin) -> laravel::Result<()> {
    let from = target.status;
    if !matches!(from, UserStatus::Suspended | UserStatus::Deactivated) {
        invalid!(user => "users.reactivation.not_allowed");
    }

    db::transaction(async |_| {
        if let Some(mut suspension) = Suspension::current(target.id).await? {
            update!(suspension {
                lifted_at: laravel::now(),
                lifted_by: Some(actor.id),
            })
            .await?;
        }
        if let Some(mut deactivation) = Deactivation::current(target.id).await? {
            update!(deactivation {
                reactivated_at: laravel::now(),
                reactivated_by: Some(actor.id),
            })
            .await?;
        }
        update!(target {
            status: UserStatus::Active
        })
        .await?;
        origin
            .entry("user.reactivated")
            .target("user", target.id)
            .after(json!({ "from": from.code() }))
            .record()
            .await
    })
    .await
}
