//! Les droits d'un utilisateur, calculés depuis ses rôles en base : les siens et ceux que ses
//! équipes lui font hériter (RG-07, D-123), une fois par requête.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use laravel::auth::Access;
use laravel::container::Inject;
use laravel::prelude::*;

use super::{Role, RoleCapability, User, UserStatus};
use crate::modules::core::authz::{Authorizer, Reach, Scope, TeamDirectory};

/// Ce que les rôles d'un utilisateur lui accordent.
#[derive(Debug, Default)]
pub struct Grants {
    /// Un rôle personnel `is_super` : toutes les capabilities, en portée « Tous ». Un rôle hérité
    /// d'une équipe ne le donne jamais (D-123).
    pub is_super: bool,
    /// Les capabilities accordées explicitement, triées, sans doublon.
    pub capabilities: Vec<String>,
    /// La portée de chacune : la plus large de ses rôles (D-123).
    pub scopes: HashMap<String, Scope>,
}

impl Grants {
    pub fn allows(&self, capability: &str) -> bool {
        self.is_super || self.scopes.contains_key(capability)
    }

    /// La portée accordée pour `capability`, `None` si elle ne l'est pas.
    pub fn scope(&self, capability: &str) -> Option<Scope> {
        match self.is_super {
            true => Some(Scope::All),
            false => self.scopes.get(capability).copied(),
        }
    }
}

/// Les droits de `user` pour la requête en cours (calculés au premier appel).
pub async fn grants_for(user: &User) -> laravel::Result<Arc<Grants>> {
    grants_of(user.id).await
}

#[laravel::once]
async fn grants_of(user_id: u64) -> laravel::Result<Arc<Grants>> {
    let Some(user) = User::find(user_id).await? else {
        return Ok(Arc::default());
    };
    let personal = user.roles().get().await?;
    let is_super = personal.iter().any(|role| role.is_super);
    let mut role_ids: Vec<u64> = personal.iter().map(|role| role.id).collect();
    let inherited = teams().await?.inherited_role_ids(user_id).await?;
    if !inherited.is_empty() {
        let ordinary = Role::query()
            .filter(Role::id.is_in(&inherited) & Role::is_super.eq(false))
            .get()
            .await?;
        role_ids.extend(ordinary.into_iter().map(|role| role.id));
    }
    role_ids.sort_unstable();
    role_ids.dedup();

    let mut scopes: HashMap<String, Scope> = HashMap::new();
    if !role_ids.is_empty() {
        for granted in RoleCapability::query()
            .filter(RoleCapability::role_id.is_in(&role_ids))
            .get()
            .await?
        {
            let scope = Scope::from_code(&granted.scope).unwrap_or(Scope::All);
            scopes
                .entry(granted.capability)
                .and_modify(|widest| *widest = (*widest).max(scope))
                .or_insert(scope);
        }
    }
    let mut capabilities: Vec<String> = scopes.keys().cloned().collect();
    capabilities.sort();

    Ok(Arc::new(Grants {
        is_super,
        capabilities,
        scopes,
    }))
}

async fn teams() -> laravel::Result<Inject<dyn TeamDirectory>> {
    laravel::resolve::<dyn TeamDirectory>().await
}

/// Les comptes que `capability` laisse atteindre à `user` (D-032) : tous, lui seul (« Soi »),
/// ou les membres de ses équipes et lui-même (« Équipe »).
pub async fn user_reach(user: &User, capability: &str) -> laravel::Result<Reach> {
    Ok(match grants_for(user).await?.scope(capability) {
        None => Reach::nothing(),
        Some(Scope::All) => Reach::All,
        Some(Scope::Own) => Reach::Only(vec![user.id]),
        Some(Scope::Team) => {
            let directory = teams().await?;
            let mut ids = directory.member_ids(&directory.team_ids(user.id).await?).await?;
            ids.push(user.id);
            ids.sort_unstable();
            ids.dedup();
            Reach::Only(ids)
        }
    })
}

/// Les équipes que `capability` laisse atteindre à `user` : toutes, ou les siennes (« Soi » et
/// « Équipe », 05 §4).
pub async fn team_reach(user: &User, capability: &str) -> laravel::Result<Reach> {
    Ok(match grants_for(user).await?.scope(capability) {
        None => Reach::nothing(),
        Some(Scope::All) => Reach::All,
        Some(Scope::Own | Scope::Team) => Reach::Only(teams().await?.team_ids(user.id).await?),
    })
}

/// 403 sans le droit, 404 pour ce qui est hors de sa portée (D-123, CA-14), comme si la fiche
/// n'existait pas.
fn access_within(allowed: bool, reach: &Reach, id: u64) -> Access {
    if !allowed {
        Access::deny_with_status(403)
    } else if reach.contains(id) {
        Access::allow()
    } else {
        Access::deny_as_not_found()
    }
}

/// `user` peut-il exercer `capability` sur le compte `target_id` ?
pub async fn user_access(user: &User, capability: &str, target_id: u64) -> laravel::Result<Access> {
    let allowed = grants_for(user).await?.allows(capability);
    Ok(access_within(allowed, &user_reach(user, capability).await?, target_id))
}

/// `user` peut-il exercer `capability` sur l'équipe `team_id` ?
pub async fn team_access(user: &User, capability: &str, team_id: u64) -> laravel::Result<Access> {
    let allowed = grants_for(user).await?.allows(capability);
    Ok(access_within(allowed, &team_reach(user, capability).await?, team_id))
}

/// L'implémentation du contrat `core::authz::Authorizer`, enregistrée par le provider.
pub struct RoleAuthorizer;

#[async_trait]
impl Authorizer for RoleAuthorizer {
    async fn authenticated(&self, request: &Request) -> laravel::Result<bool> {
        Ok(request.user::<User>().await?.is_some())
    }

    async fn allows(&self, request: &Request, capability: &str) -> laravel::Result<bool> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(false);
        };

        Ok(grants_for(&user).await?.allows(capability))
    }
}

/// `user` a-t-il `capability` (via un rôle `is_super` ou `role_capability`) ?
pub async fn user_can(user: &User, capability: &str) -> laravel::Result<bool> {
    Ok(grants_for(user).await?.allows(capability))
}

/// Les ids des comptes **actifs** qui ont au moins un rôle `is_super`. RG-08 : il en reste
/// toujours un.
pub async fn super_admin_ids() -> laravel::Result<Vec<u64>> {
    let mut ids = Vec::new();
    for role in Role::query().filter(Role::is_super.eq(true)).get().await? {
        ids.extend(
            role.users()
                .get()
                .await?
                .into_iter()
                .filter(|user| user.status == UserStatus::Active)
                .map(|user| user.id),
        );
    }
    ids.sort();
    ids.dedup();
    Ok(ids)
}
