use laravel::db;
use laravel::model::{create, update};
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::access::revoke_access;
use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::settings::{ReferenceList, ReferenceValue};
use crate::modules::users::guards;
use crate::modules::users::models::{Deactivation, Suspension};

/// `active` ou `suspended` → `deactivated` (05 §7, D-085) : motif de départ (RG-14), la
/// suspension en cours est close, sessions et jetons fermés. Le bouton arrive avec M29 (U3).
pub async fn handle(
    actor: &User,
    target: &mut User,
    reason_id: u64,
    comment: Option<String>,
    origin: &Origin,
) -> laravel::Result<()> {
    guards::not_self(actor, target, "users.deactivation.cannot_self")?;
    if !matches!(target.status, UserStatus::Active | UserStatus::Suspended) {
        invalid!(user => "users.deactivation.not_allowed");
    }
    guards::keeps_active_super(target, "users.deactivation.last_super_admin").await?;
    let Some(reason) = ReferenceValue::find_in(ReferenceList::DepartureReasons, reason_id).await? else {
        invalid!(reason_id => "core.validation.exists");
    };
    let comment = comment.filter(|comment| !comment.trim().is_empty());

    db::transaction(async |_| {
        if let Some(mut suspension) = Suspension::current(target.id).await? {
            update!(suspension {
                lifted_at: laravel::now(),
                lifted_by: Some(actor.id),
            })
            .await?;
        }
        create!(Deactivation {
            user_id: target.id,
            reason_id: reason.id,
            comment: comment.as_deref(),
            deactivated_at: laravel::now(),
            deactivated_by: Some(actor.id),
            reactivated_at: None::<Timestamp>,
            reactivated_by: None::<u64>,
        })
        .await?;
        update!(target {
            status: UserStatus::Deactivated
        })
        .await?;
        let closed = revoke_access(target).await?;
        origin
            .entry("user.deactivated")
            .target("user", target.id)
            .after(json!({ "reason": reason.code, "closed": closed }))
            .record()
            .await
    })
    .await
}
