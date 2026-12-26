use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;
use serde_json::{Map, Value, json};

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::settings::{ReferenceList, ReferenceValue};
use crate::modules::users::models::UserProfile;
use crate::modules::users::validators::UpdateProfile;

/// M28 : enregistre le profil (compte et `user_profiles`) et trace les champs changés
/// (`user.updated`, avant et après, sans secret).
pub async fn handle(target: &mut User, input: UpdateProfile, origin: &Origin) -> laravel::Result<()> {
    let phone = input
        .phone
        .map(|phone| phone.split_whitespace().collect::<String>())
        .filter(|phone| !phone.is_empty());
    if let Some(phone) = &phone
        && User::query()
            .filter(User::phone.eq(phone) & User::id.ne(target.id))
            .exists()
            .await?
    {
        invalid!(phone => "users.profile.phone_taken");
    }
    if input.manager_id == Some(target.id) {
        invalid!(manager_id => "users.profile.manager_self");
    }
    if let Some(id) = input.job_title_id
        && ReferenceValue::find_in(ReferenceList::JobTitles, id).await?.is_none()
    {
        invalid!(job_title_id => "core.validation.exists");
    }
    if let Some(id) = input.site_id
        && ReferenceValue::find_in(ReferenceList::Sites, id).await?.is_none()
    {
        invalid!(site_id => "core.validation.exists");
    }

    let profile = UserProfile::of(target.id).await?;
    let before = snapshot(target, profile.as_ref());

    db::transaction(async |_| {
        update!(target {
            name: User::full_name(&input.first_name, &input.last_name),
            first_name: input.first_name.trim(),
            last_name: input.last_name.trim(),
            email: &input.email,
            phone: phone.as_deref(),
            locale: input.locale.as_deref(),
            timezone: input.timezone.as_deref(),
        })
        .await?;
        let profile = match profile {
            Some(mut profile) => {
                update!(profile {
                    job_title_id: input.job_title_id,
                    site_id: input.site_id,
                    manager_id: input.manager_id,
                })
                .await?;
                profile
            }
            None => {
                create!(UserProfile {
                    user_id: target.id,
                    job_title_id: input.job_title_id,
                    site_id: input.site_id,
                    manager_id: input.manager_id,
                })
                .await?
            }
        };

        let after = snapshot(target, Some(&profile));
        let (before, after) = changes(before, after);
        if !after.is_empty() {
            origin
                .entry("user.updated")
                .target("user", target.id)
                .before(Value::Object(before))
                .after(Value::Object(after))
                .record()
                .await?;
        }
        Ok(())
    })
    .await
}

fn snapshot(user: &User, profile: Option<&UserProfile>) -> Map<String, Value> {
    let value = json!({
        "first_name": user.first_name,
        "last_name": user.last_name,
        "email": user.email,
        "phone": user.phone,
        "locale": user.locale,
        "timezone": user.timezone,
        "job_title_id": profile.and_then(|profile| profile.job_title_id),
        "site_id": profile.and_then(|profile| profile.site_id),
        "manager_id": profile.and_then(|profile| profile.manager_id),
    });
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

/// Seuls les champs qui ont changé.
fn changes(before: Map<String, Value>, after: Map<String, Value>) -> (Map<String, Value>, Map<String, Value>) {
    let mut old = Map::new();
    let mut new = Map::new();
    for (key, value) in after {
        let previous = before.get(&key).cloned().unwrap_or(Value::Null);
        if previous != value {
            old.insert(key.clone(), previous);
            new.insert(key, value);
        }
    }
    (old, new)
}
