use crate::modules::core::authz::{ALL_ONLY, Capability, CapabilitySpec, GridAction, OWN_OR_ALL};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlogCapability {
    /// Écrire des brouillons, sous son propre profil d'auteur.
    Write,
    /// Publier, dépublier, modifier un article publié, signer pour un autre auteur.
    Publish,
    Delete,
    /// Catégories, tags et auteurs.
    Taxonomy,
}

impl Capability for BlogCapability {
    fn name(self) -> &'static str {
        match self {
            Self::Write => "blog.write",
            Self::Publish => "blog.publish",
            Self::Delete => "blog.delete",
            Self::Taxonomy => "blog.taxonomy",
        }
    }

    fn all() -> &'static [Self] {
        &[Self::Write, Self::Publish, Self::Delete, Self::Taxonomy]
    }

    fn spec(self) -> CapabilitySpec {
        let (resource, resource_hint, action, label) = match self {
            Self::Write => (
                "blog.grid.posts",
                "blog.grid.posts_hint",
                GridAction::Create,
                "blog.grid.write",
            ),
            Self::Publish => (
                "blog.grid.posts",
                "blog.grid.posts_hint",
                GridAction::Approve,
                "blog.grid.publish",
            ),
            Self::Delete => (
                "blog.grid.posts",
                "blog.grid.posts_hint",
                GridAction::Delete,
                "blog.grid.delete",
            ),
            Self::Taxonomy => (
                "blog.grid.taxonomy",
                "blog.grid.taxonomy_hint",
                GridAction::Update,
                "blog.grid.taxonomy_label",
            ),
        };
        CapabilitySpec {
            name: self.name(),
            group: "blog.grid.group",
            resource,
            resource_hint,
            action,
            label,
            object: if resource == "blog.grid.posts" {
                "blog.grid.posts_object"
            } else {
                "blog.grid.taxonomy_object"
            },
            scopes: match self {
                Self::Write | Self::Delete => OWN_OR_ALL,
                Self::Publish | Self::Taxonomy => ALL_ONLY,
            },
        }
    }
}
