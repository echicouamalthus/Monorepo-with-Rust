use laravel::db::seeder;
use laravel::time::{Dates, ToSpan};
use serde_json::json;

use crate::modules::auth::{Role, User};
use crate::modules::core::audit::{AuditLog, Origin};
use crate::modules::rbac::models::AccessRequest;
use crate::modules::rbac::queries::roles::CHANGES;

/// La dernière modification de chaque rôle de démonstration (colonne « Dernière modification »
/// de S40 dans la maquette) : rôle, auteur, il y a combien de jours. Après `users_demo`.
/// Peut être relancé : un rôle qui a déjà une modification est laissé tel quel. Ajoute aussi les
/// demandes d'accès de S43.
#[seeder]
pub async fn rbac_demo() -> laravel::Result<()> {
    let log = laravel::resolve::<dyn AuditLog>().await?;
    let now = laravel::now();
    for (name, author, days) in [
        ("manager-ops", "awa.mensah@mzgroupe.ci", 10),
        ("accountant", "awa.mensah@mzgroupe.ci", 7),
        ("developer", "ibrahim.sow@mzgroupe.ci", 23),
        ("sales", "awa.mensah@mzgroupe.ci", 27),
        ("support", "mariam.traore@mzgroupe.ci", 35),
        ("hr", "awa.mensah@mzgroupe.ci", 51),
        ("warehouse", "kofi.diallo@mzgroupe.ci", 56),
    ] {
        let Some(role) = Role::query().filter(Role::name.eq(name)).first().await? else {
            continue;
        };
        if !log.latest_about("role", &[role.id], &CHANGES).await?.is_empty() {
            continue;
        }
        let author = User::query().filter(User::email.eq(author)).first().await?;
        Origin {
            actor_id: author.map(|author| author.id),
            ..Origin::system()
        }
        .entry("role.updated")
        .target("role", role.id)
        // S51 montre ce qui a changé : un droit ouvert, comme l'enregistre `update_role`.
        .before(json!({ "permissions": 4, "rights": { "users.view": "team", "audit.view": "none" } }))
        .after(json!({ "permissions": 6, "rights": { "users.view": "all", "audit.view": "all" } }))
        .at(now.minus((days as i64).days()).timestamp())
        .record()
        .await?;
    }
    access_requests_demo().await
}

/// Les trois demandes « À traiter » de S43 dans la maquette, s'il n'y a encore aucune demande.
async fn access_requests_demo() -> laravel::Result<()> {
    if AccessRequest::query().exists().await? {
        return Ok(());
    }
    for (email, capability, path, screen, message) in [
        (
            "yao.kouassi@mzgroupe.ci",
            "audit.view",
            "/admin/audit",
            "audit.nav.module",
            Some("Je dois vérifier les connexions de mon équipe pour l'audit interne de janvier."),
        ),
        (
            "mariam.traore@mzgroupe.ci",
            "users.invite",
            "/admin/users/invite",
            "users.nav.users",
            Some("Deux stagiaires arrivent lundi dans l'équipe."),
        ),
        (
            "moussa.kone@mzgroupe.ci",
            "rbac.view",
            "/admin/roles",
            "rbac.nav.roles",
            None,
        ),
    ] {
        let Some(user) = User::query().filter(User::email.eq(email)).first().await? else {
            continue;
        };
        laravel::model::create!(AccessRequest {
            user_id: user.id,
            capability: Some(capability),
            path,
            screen: Some(screen),
            message,
            status: "sent",
        })
        .await?;
    }
    Ok(())
}
