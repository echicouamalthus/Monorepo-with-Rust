use crate::modules::core::authz::{ALL_ONLY, Capability, CapabilitySpec, GridAction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RbacCapability {
    /// Voir les rôles et les comparer (S40, S42).
    View,
    /// Créer, modifier, dupliquer, supprimer un rôle (S41, M40 à M43).
    Manage,
}

impl Capability for RbacCapability {
    fn name(self) -> &'static str {
        match self {
            Self::View => "rbac.view",
            Self::Manage => "rbac.manage",
        }
    }

    fn all() -> &'static [Self] {
        &[Self::View, Self::Manage]
    }

    fn spec(self) -> CapabilitySpec {
        let (action, label) = match self {
            Self::View => (GridAction::View, "rbac.grid.view"),
            Self::Manage => (GridAction::Update, "rbac.grid.manage"),
        };
        CapabilitySpec {
            name: self.name(),
            group: "core.grid.administration",
            resource: "rbac.grid.roles",
            resource_hint: "rbac.grid.roles_hint",
            action,
            label,
            object: "rbac.grid.roles_object",
            scopes: ALL_ONLY,
        }
    }
}
