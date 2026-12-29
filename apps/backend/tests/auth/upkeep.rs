//! L'entretien en arrière-plan (J4) : purge des sessions inactives (D-058) et réessais des
//! e-mails (D-067).

use app::modules::auth::access::prune_idle_sessions;
use app::modules::auth::mail::SendNotice;
use app::modules::auth::{SessionRecord, User};
use app::modules::settings::Setting;
use laravel::db::{self, values};
use laravel::model::create;
use laravel::queue::Job;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

async fn session(id: &str, user: &User, idle_minutes: i64) -> laravel::Result<()> {
    db::table("sessions")
        .insert(values! {
            id: id,
            user_id: user.id,
            payload: "",
            last_activity: laravel::now().minus(idle_minutes.minutes()).timestamp(),
        })
        .await?;
    Ok(())
}

async fn remaining() -> laravel::Result<Vec<String>> {
    let mut ids: Vec<String> = SessionRecord::query()
        .get()
        .await?
        .into_iter()
        .map(|session| session.id)
        .collect();
    ids.sort();
    Ok(ids)
}

#[laravel::test]
async fn idle_sessions_are_pruned_after_120_minutes_by_default(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    session("fresh", &user, 30).await?;
    session("idle-90", &user, 90).await?;
    session("idle-180", &user, 180).await?;

    assert_eq!(prune_idle_sessions().await?, 1);
    assert_eq!(remaining().await?, ["fresh", "idle-90"]);
    Ok(())
}

#[laravel::test]
async fn the_idle_time_follows_the_setting(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    session("fresh", &user, 30).await?;
    session("idle-90", &user, 90).await?;
    create!(Setting {
        key: "auth.session_idle_minutes",
        value: json!(60),
        updated_by: None::<u64>,
    })
    .await?;

    assert_eq!(prune_idle_sessions().await?, 1);
    assert_eq!(remaining().await?, ["fresh"]);
    Ok(())
}

#[test]
fn emails_are_tried_five_times_with_growing_delays() {
    let options = SendNotice::options();
    assert_eq!(options.tries, Some(5));
    let minutes: Vec<i64> = options
        .backoff
        .iter()
        .map(|delay| i64::try_from(delay.as_secs() / 60).unwrap_or_default())
        .collect();
    assert_eq!(minutes, [1, 5, 15, 60]);
}
