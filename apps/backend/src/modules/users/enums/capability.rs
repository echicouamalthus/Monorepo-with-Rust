use crate::modules::core::authz::{ALL_ONLY, ANY_SCOPE, Capability, CapabilitySpec, GridAction, Scope, TEAM_OR_ALL};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsersCapability {
    View,
    /// Inviter, ou créer les comptes avec un mot de passe temporaire ; renvoyer, révoquer (D-076).
    Invite,
    /// Importer un fichier CSV (S26, D-057) : chaque ligne valide devient une invitation.
    Import,
    Update,
    /// Envoyer un lien de réinitialisation ou générer un mot de passe temporaire (M23).
    ResetPassword,
    /// Réinitialiser la double authentification d'un autre compte (M64, case de M23, D-121).
    ResetTwoFactor,
    /// Suspendre, désactiver et réactiver (05 §4). Il remplace la suppression (D-052).
    Suspend,
    Impersonate,
    /// Attribuer et retirer un rôle direct (M24, M25, M29). Déclaré ici, où il s'applique ;
    /// le reste de l'administration des rôles est dans `rbac` (D-063, D-076).
    AssignRoles,
}

/// Le groupe « Administration » du socle : la grille le fusionne avec celui de `core`.
const ADMINISTRATION: &str = "core.grid.administration";

impl Capability for UsersCapability {
    fn name(self) -> &'static str {
        match self {
            Self::View => "users.view",
            Self::Invite => "users.invite",
            Self::Import => "users.import",
            Self::Update => "users.update",
            Self::ResetPassword => "users.reset_password",
            Self::ResetTwoFactor => "users.reset_two_factor",
            Self::Suspend => "users.suspend",
            Self::Impersonate => "users.impersonate",
            Self::AssignRoles => "rbac.assign",
        }
    }

    fn all() -> &'static [Self] {
        &[
            Self::View,
            Self::Invite,
            Self::Import,
            Self::Update,
            Self::ResetPassword,
            Self::ResetTwoFactor,
            Self::Suspend,
            Self::Impersonate,
            Self::AssignRoles,
        ]
    }

    fn spec(self) -> CapabilitySpec {
        let accounts = |action, label, scopes: &'static [Scope]| CapabilitySpec {
            name: self.name(),
            group: ADMINISTRATION,
            resource: "users.grid.accounts",
            resource_hint: "users.grid.accounts_hint",
            action,
            label,
            object: "users.grid.accounts_object",
            scopes,
        };
        match self {
            Self::View => accounts(GridAction::View, "users.grid.view", ANY_SCOPE),
            Self::Invite => accounts(GridAction::Create, "users.grid.invite", ALL_ONLY),
            Self::Import => accounts(GridAction::Other, "users.grid.import", ALL_ONLY),
            Self::Update => accounts(GridAction::Update, "users.grid.update", ANY_SCOPE),
            Self::ResetPassword => accounts(GridAction::Other, "users.grid.reset_password", TEAM_OR_ALL),
            // Portée « Tous » seule : avec le mot de passe, elle permettrait de prendre un compte (D-121).
            Self::ResetTwoFactor => accounts(GridAction::Other, "users.grid.reset_two_factor", ALL_ONLY),
            Self::Suspend => accounts(GridAction::Other, "users.grid.suspend", TEAM_OR_ALL),
            Self::Impersonate => accounts(GridAction::Other, "users.grid.impersonate", ALL_ONLY),
            // La ligne « Rôles et permissions » de `rbac`, qui suit dans le catalogue.
            Self::AssignRoles => CapabilitySpec {
                name: self.name(),
                group: ADMINISTRATION,
                resource: "rbac.grid.roles",
                resource_hint: "rbac.grid.roles_hint",
                action: GridAction::Other,
                label: "rbac.grid.assign",
                object: "rbac.grid.roles_object",
                scopes: TEAM_OR_ALL,
            },
        }
    }
}
