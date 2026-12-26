//! Garde-fous vérifiés par les actions, quel que soit le droit de l'auteur (05 §4).

use laravel::validation::invalid;

use crate::modules::auth::User;
use crate::modules::auth::authz::super_admin_ids;

/// RG-09 : on n'agit pas ainsi sur son propre compte.
pub fn not_self(actor: &User, target: &User, refusal: &'static str) -> laravel::Result<()> {
    if actor.id == target.id {
        invalid!(user => refusal);
    }
    Ok(())
}

/// RG-08, pour une action groupée : `target` est-il le dernier super-administrateur actif ?
/// Le compte est alors laissé de côté au lieu de refuser toute la sélection.
pub async fn is_last_active_super(target: &User) -> laravel::Result<bool> {
    Ok(super_admin_ids().await? == [target.id])
}

/// RG-08 : le dernier super-administrateur actif le reste.
pub async fn keeps_active_super(target: &User, refusal: &'static str) -> laravel::Result<()> {
    if super_admin_ids().await? == [target.id] {
        invalid!(user => refusal);
    }
    Ok(())
}
