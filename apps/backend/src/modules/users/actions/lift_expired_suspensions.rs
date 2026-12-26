use laravel::db;
use laravel::model::update;

use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::users::models::Suspension;

/// Fin de suspension planifiée (`user.suspension_lifted`, acteur système) : ne touche qu'aux
/// comptes encore suspendus, jamais à un compte désactivé (05 §3.2). Renvoie le nombre de comptes.
pub async fn handle() -> laravel::Result<u64> {
    let now = laravel::now();
    let expired = Suspension::query()
        .filter(Suspension::lifted_at.is_null() & Suspension::ends_at.le(now.timestamp()))
        .get()
        .await?;
    let mut lifted = 0;
    for mut suspension in expired {
        let Some(mut user) = User::find(suspension.user_id).await? else {
            continue;
        };
        db::transaction(async |_| {
            update!(suspension {
                lifted_at: laravel::now()
            })
            .await?;
            if user.status == UserStatus::Suspended {
                update!(user {
                    status: UserStatus::Active
                })
                .await?;
                lifted += 1;
                Origin::system()
                    .entry("user.suspension_lifted")
                    .target("user", user.id)
                    .record()
                    .await?;
            }
            Ok(())
        })
        .await?;
    }
    Ok(lifted)
}
