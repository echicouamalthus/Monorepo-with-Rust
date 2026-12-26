use laravel::model::{BelongsToMany, HasMany, create, join_row, model, row};
use laravel::time::Timestamp;

use super::User;

/// Un rôle regroupe des capabilities (`role_capability`). `is_super` les accorde toutes.
#[model]
pub struct Role {
    pub id: u64,
    pub name: String,
    pub label: String,
    pub description: Option<String>,
    pub is_super: bool,
    /// Rôle système : ni supprimable ni renommable (D-089). Tout rôle super l'est.
    #[default]
    pub is_system: bool,
    /// Ses membres doivent activer la 2FA et ne peuvent plus la désactiver (D-117).
    #[default]
    pub requires_two_factor: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub capabilities: HasMany<RoleCapability>,

    #[belongs_to_many]
    pub users: BelongsToMany<User, RoleAssignment>,
}

/// La ligne `role_user` : qui a attribué le rôle, et quand (M24).
#[join_row(table = "role_user")]
pub struct RoleAssignment {
    pub assigned_by: Option<u64>,
    pub created_at: Option<Timestamp>,
}

impl Role {
    pub const SUPER_ADMIN: &str = "super-admin";
    pub const MEMBER: &str = "member";

    /// Le rôle `name`, créé s'il n'existe pas encore.
    pub async fn named(name: &str, label: &str, is_super: bool) -> laravel::Result<Self> {
        Role::first_or_create(
            Role::name.eq(name),
            create!(Role {
                name,
                label,
                is_super,
                is_system: is_super
            }),
        )
        .await
    }
}

/// Une capability accordée à un rôle. Le nom vient du code des modules (`<domaine>.<action>`).
#[model(table = "role_capability")]
pub struct RoleCapability {
    pub id: u64,
    pub role_id: u64,
    pub capability: String,
    /// `own`, `team` ou `all` (D-032) ; `all` par défaut.
    #[default]
    pub scope: String,
}

impl RoleCapability {
    pub async fn grant(role: &Role, capabilities: &[&str]) -> laravel::Result<()> {
        if capabilities.is_empty() {
            return Ok(());
        }
        let rows: Vec<_> = capabilities
            .iter()
            .map(|capability| {
                row!(RoleCapability {
                    role_id: role.id,
                    capability: *capability
                })
            })
            .collect();
        RoleCapability::upsert(
            rows,
            (RoleCapability::role_id, RoleCapability::capability),
            [RoleCapability::capability],
        )
        .await?;
        Ok(())
    }
}
