mod contracts;

use laravel::schedule::{self, Schedule};

use crate::modules::auth::access::prune_idle_sessions;
use crate::modules::users::actions::{expire_invitations, lift_expired_suspensions};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // `LiftExpiredSuspensions` (02 §5.3) : la fin de suspension prévue rend l'accès.
    schedule.call(lift_expired_suspensions_task).hourly();
    // `ExpireInvitations` (RG-15) : un lien échu passe à « expirée ».
    schedule.call(expire_invitations_task).hourly();
    // `PruneExpiredSessions` (D-058) : les sessions inactives depuis `auth.session_idle_minutes`.
    schedule.call(prune_idle_sessions_task).daily();
}

async fn prune_idle_sessions_task() -> laravel::Result<()> {
    prune_idle_sessions().await?;
    Ok(())
}

async fn expire_invitations_task() -> laravel::Result<()> {
    expire_invitations::handle().await?;
    Ok(())
}

async fn lift_expired_suspensions_task() -> laravel::Result<()> {
    lift_expired_suspensions::handle().await?;
    Ok(())
}
