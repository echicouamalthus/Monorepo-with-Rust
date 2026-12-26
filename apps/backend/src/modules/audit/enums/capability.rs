use crate::modules::core::authz::{ALL_ONLY, Capability, CapabilitySpec, GridAction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuditCapability {
    /// Consulter le journal et l'onglet Activité (S24).
    View,
    /// Exporter le journal en CSV (M50).
    Export,
}

impl Capability for AuditCapability {
    fn name(self) -> &'static str {
        match self {
            Self::View => "audit.view",
            Self::Export => "audit.export",
        }
    }

    fn all() -> &'static [Self] {
        &[Self::View, Self::Export]
    }

    fn spec(self) -> CapabilitySpec {
        let (action, label) = match self {
            Self::View => (GridAction::View, "audit.grid.view"),
            Self::Export => (GridAction::Export, "audit.grid.export"),
        };
        CapabilitySpec {
            name: self.name(),
            group: "core.grid.administration",
            resource: "audit.grid.log",
            resource_hint: "audit.grid.log_hint",
            action,
            label,
            object: "audit.grid.log_object",
            scopes: ALL_ONLY,
        }
    }
}
