use laravel::db;
use laravel::model::{create, update};
use laravel::time::{Dates, Timestamp, ToSpan};
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::access::revoke_access;
use crate::modules::auth::mail::deliver;
use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::settings::{ReferenceList, ReferenceValue};
use crate::modules::users::guards;
use crate::modules::users::mail as notices;
use crate::modules::users::models::Suspension;
use crate::modules::users::validators::SuspendUser;

/// Le choix « Réactivation » de M21, en date de fin (`None` : réactivation manuelle).
pub fn ends_at(reactivation: &str) -> Option<Timestamp> {
    let days = match reactivation {
        "days_7" => 7,
        "days_30" => 30,
        "days_90" => 90,
        _ => return None,
    };
    Some(laravel::now().plus(days.days()).timestamp())
}

/// `active` → `suspended` (05 §7) : motif obligatoire (RG-14), sessions et jetons fermés.
/// Renvoie le nombre de sessions et de jetons fermés.
pub async fn handle(actor: &User, target: &mut User, input: SuspendUser, origin: &Origin) -> laravel::Result<u64> {
    guards::not_self(actor, target, "users.suspension.cannot_self")?;
    if target.status != UserStatus::Active {
        invalid!(user => "users.suspension.not_active");
    }
    guards::keeps_active_super(target, "users.suspension.last_super_admin").await?;
    let Some(reason) = ReferenceValue::find_in(ReferenceList::SuspensionReasons, input.reason_id).await? else {
        invalid!(reason_id => "core.validation.exists");
    };
    let ends_at = ends_at(&input.reactivation);
    let notify = input.notify;
    let comment = input.comment.filter(|comment| !comment.trim().is_empty());

    db::transaction(async |_| {
        create!(Suspension {
            user_id: target.id,
            reason_id: reason.id,
            comment: comment.as_deref(),
            starts_at: laravel::now(),
            ends_at,
            suspended_by: Some(actor.id),
            lifted_at: None::<Timestamp>,
            lifted_by: None::<u64>,
        })
        .await?;
        update!(target {
            status: UserStatus::Suspended
        })
        .await?;
        let closed = revoke_access(target).await?;
        origin
            .entry("user.suspended")
            .target("user", target.id)
            .after(json!({ "reason": reason.code, "ends_at": ends_at, "closed": closed, "notified": notify }))
            .record()
            .await?;
        // « Prévenir par email » : l'avis part une fois la suspension enregistrée.
        if notify {
            deliver(
                target,
                notices::suspension(target, ends_at, &reason.label_fr, &reason.label_en),
            )
            .await?;
        }
        Ok(closed)
    })
    .await
}
