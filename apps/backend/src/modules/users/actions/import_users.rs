use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::create;
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::teams::actions::{add_members, may_assign_roles};
use crate::modules::teams::models::Team;
use crate::modules::users::imports::CheckedFile;
use crate::modules::users::invitations;
use crate::modules::users::models::UserProfile;

/// S26 (D-057, CA-11) : chaque ligne prête devient un compte `invited`. `invite` lui envoie
/// son lien (`user.invited`) ; sinon le compte attend d'être invité depuis la liste. Un seul
/// `user.imported` résume le fichier (05 §6). Les comptes rejoignent ensuite les équipes de leur
/// ligne. Renvoie le nombre de comptes créés.
pub async fn handle(
    actor: &User,
    file: &CheckedFile,
    file_name: &str,
    invite: bool,
    origin: &Origin,
) -> laravel::Result<usize> {
    let mut team_ids: Vec<u64> = file.ready.iter().flat_map(|row| row.team_ids.iter().copied()).collect();
    team_ids.sort_unstable();
    team_ids.dedup();
    let teams = if team_ids.is_empty() {
        Vec::new()
    } else {
        Team::query().filter(Team::id.is_in(&team_ids)).get().await?
    };
    // D-123, vérifié avant de créer le moindre compte.
    if teams.iter().any(|team| team.default_role_id.is_some()) && !may_assign_roles(origin).await? {
        invalid!(file => "teams.team.assign_required");
    }

    let joined = db::transaction(async |_| {
        let mut joined: Vec<(u64, u64)> = Vec::new();
        for row in &file.ready {
            let user = create!(User {
                name: User::full_name(&row.first_name, &row.last_name),
                first_name: &row.first_name,
                last_name: &row.last_name,
                email: &row.email,
                phone: row.phone.as_deref(),
                password: None::<PasswordHash>,
                status: UserStatus::Invited,
            })
            .await?;
            if row.job_title_id.is_some() || row.site_id.is_some() {
                create!(UserProfile {
                    user_id: user.id,
                    job_title_id: row.job_title_id,
                    site_id: row.site_id,
                    manager_id: None::<u64>,
                })
                .await?;
            }
            user.roles().sync(&row.role_ids).await?;
            joined.extend(row.team_ids.iter().map(|team_id| (*team_id, user.id)));
            if invite {
                invitations::issue(&user, actor).await?;
                origin
                    .entry("user.invited")
                    .target("user", user.id)
                    .after(json!({ "email": user.email, "import": file_name }))
                    .record()
                    .await?;
            }
        }
        origin
            .entry("user.imported")
            .after(json!({
                "file": file_name,
                "created": file.ready.len(),
                "rejected": file.ignored.len(),
                "invited": invite,
            }))
            .record()
            .await?;
        Ok(joined)
    })
    .await?;
    for team in &teams {
        let members: Vec<u64> = joined
            .iter()
            .filter(|(team_id, _)| *team_id == team.id)
            .map(|(_, user_id)| *user_id)
            .collect();
        add_members::handle(team, &members, origin).await?;
    }
    Ok(file.ready.len())
}
