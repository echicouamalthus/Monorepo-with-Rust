use crate::modules::core::authz::{ALL_ONLY, ANY_SCOPE, Capability, CapabilitySpec, GridAction, Scope, TEAM_OR_ALL};

/// Les droits du module (05 §4). « Équipe » et « Ses propres » désignent ses équipes ; elles
/// seront appliquées avec les portées (T4c).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamsCapability {
    /// Voir la liste S30 et une équipe S31.
    View,
    /// Créer une équipe (M30).
    Create,
    /// Modifier une équipe et choisir son rôle par défaut (M31).
    Update,
    /// Ajouter et retirer des membres (M27, M32, M33).
    ManageMembers,
    /// Supprimer une équipe (M34).
    Delete,
}

impl Capability for TeamsCapability {
    fn name(self) -> &'static str {
        match self {
            Self::View => "teams.view",
            Self::Create => "teams.create",
            Self::Update => "teams.update",
            Self::ManageMembers => "teams.manage_members",
            Self::Delete => "teams.delete",
        }
    }

    fn all() -> &'static [Self] {
        &[
            Self::View,
            Self::Create,
            Self::Update,
            Self::ManageMembers,
            Self::Delete,
        ]
    }

    fn spec(self) -> CapabilitySpec {
        let teams = |action, label, scopes: &'static [Scope]| CapabilitySpec {
            name: self.name(),
            group: "core.grid.administration",
            resource: "teams.grid.teams",
            resource_hint: "teams.grid.teams_hint",
            action,
            label,
            object: "teams.grid.teams_object",
            scopes,
        };
        match self {
            Self::View => teams(GridAction::View, "teams.grid.view", ANY_SCOPE),
            Self::Create => teams(GridAction::Create, "teams.grid.create", ALL_ONLY),
            Self::Update => teams(GridAction::Update, "teams.grid.update", TEAM_OR_ALL),
            Self::ManageMembers => teams(GridAction::Other, "teams.grid.manage_members", TEAM_OR_ALL),
            Self::Delete => teams(GridAction::Delete, "teams.grid.delete", ALL_ONLY),
        }
    }
}
