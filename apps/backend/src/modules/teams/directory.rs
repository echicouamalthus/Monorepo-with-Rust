//! L'implémentation de `core::authz::TeamDirectory` (D-062) : ce que l'autorisation lit des
//! équipes. Seules les équipes actives comptent.

use async_trait::async_trait;

use crate::modules::core::authz::TeamDirectory;
use crate::modules::teams::models::{Team, TeamMember};

pub struct Directory;

/// Les équipes actives parmi `ids`.
async fn active(ids: Vec<u64>) -> laravel::Result<Vec<Team>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    Team::query()
        .filter(Team::id.is_in(&ids) & Team::active.eq(true))
        .get()
        .await
}

async fn teams_of(user_id: u64) -> laravel::Result<Vec<Team>> {
    let ids = TeamMember::query()
        .filter(TeamMember::user_id.eq(user_id))
        .get()
        .await?
        .into_iter()
        .map(|member| member.team_id)
        .collect();
    active(ids).await
}

#[async_trait]
impl TeamDirectory for Directory {
    async fn inherited_role_ids(&self, user_id: u64) -> laravel::Result<Vec<u64>> {
        let mut ids: Vec<u64> = teams_of(user_id)
            .await?
            .into_iter()
            .filter_map(|team| team.default_role_id)
            .collect();
        ids.sort_unstable();
        ids.dedup();
        Ok(ids)
    }

    async fn team_ids(&self, user_id: u64) -> laravel::Result<Vec<u64>> {
        let mut ids: Vec<u64> = teams_of(user_id).await?.into_iter().map(|team| team.id).collect();
        ids.sort_unstable();
        Ok(ids)
    }

    async fn member_ids(&self, team_ids: &[u64]) -> laravel::Result<Vec<u64>> {
        if team_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut ids: Vec<u64> = TeamMember::query()
            .filter(TeamMember::team_id.is_in(team_ids))
            .get()
            .await?
            .into_iter()
            .map(|member| member.user_id)
            .collect();
        ids.sort_unstable();
        ids.dedup();
        Ok(ids)
    }
}
