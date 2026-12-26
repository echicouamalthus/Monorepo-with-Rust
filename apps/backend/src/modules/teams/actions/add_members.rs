use laravel::db;
use laravel::model::create;
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::teams::models::{Team, TeamMember};

/// M32 : les comptes choisis qui ne sont pas déjà membres (D-123 : `rbac.assign` en plus si l'équipe
/// a un rôle par défaut) ; une entrée `team.member_added` par
/// compte. Renvoie ceux qui ont été ajoutés.
pub async fn handle(team: &Team, user_ids: &[u64], origin: &Origin) -> laravel::Result<Vec<User>> {
    if team.default_role_id.is_some() && !super::may_assign_roles(origin).await? {
        invalid!(user_ids => "teams.team.assign_required");
    }
    let present: Vec<u64> = team.members().await?.into_iter().map(|member| member.user_id).collect();
    let users = User::query()
        .filter(User::id.is_in(user_ids))
        .order_by(User::name.asc())
        .get()
        .await?
        .into_iter()
        .filter(|user| !present.contains(&user.id))
        .collect::<Vec<_>>();

    db::transaction(async |_| {
        for user in &users {
            create!(TeamMember {
                team_id: team.id,
                user_id: user.id,
                is_lead: false,
            })
            .await?;
            origin
                .entry("team.member_added")
                .target("team", team.id)
                .after(json!({ "member": user.name, "user_id": user.id }))
                .record()
                .await?;
        }
        Ok(())
    })
    .await?;
    Ok(users)
}
