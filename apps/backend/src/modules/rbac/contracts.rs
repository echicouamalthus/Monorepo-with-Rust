//! Contrats du module `rbac` (voir `core::contracts`).

use serde::Serialize;
use specta::Type;
use specta_typescript::Number;

use super::validators::{
    AccessRequestFilters, CompareRoles, DuplicateRole, GrantAccessRequest, PermissionInput, RefuseAccessRequest,
    RoleFilters, StoreAccessRequest, StoreRole, UpdateRole,
};
use crate::modules::core::authz::{GridAction, Scope};
use crate::modules::core::contracts::{Contracts, PageOf, PageProps};
use laravel::time::Timestamp;

/// Un droit accordé à un rôle, avec sa portée (D-032).
#[derive(Debug, Clone, Serialize, Type)]
pub struct Permission {
    pub capability: String,
    pub scope: Scope,
}

/// Un droit du catalogue et sa place dans la grille de l'éditeur (S41, D-111). Les textes
/// sont des clés.
#[derive(Debug, Serialize, Type)]
pub struct CatalogEntry {
    pub name: String,
    pub group: String,
    pub resource: String,
    pub resource_hint: String,
    /// La ressource dans une phrase, pour « En clair ».
    pub object: String,
    pub action: GridAction,
    pub label: String,
    /// Portées admises, de la plus étroite à la plus large (05 §4).
    pub scopes: Vec<Scope>,
}

/// Un rôle tel que le montrent la liste, l'éditeur et la comparaison.
#[derive(Debug, Clone, Serialize, Type)]
pub struct RoleSummary {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub label: String,
    pub description: Option<String>,
    pub is_super: bool,
    /// Rôle système : ni supprimable ni renommable (D-089).
    pub is_system: bool,
    /// Ses membres doivent activer la 2FA (D-117).
    pub requires_two_factor: bool,
    #[specta(type = Number)]
    pub users_count: u64,
    /// Un rôle super les a toutes, en portée « Tout ».
    pub permissions: Vec<Permission>,
    /// Dernière modification lue dans le journal ; à défaut, la date de création.
    #[specta(type = Option<String>)]
    pub updated_at: Option<laravel::time::Timestamp>,
    pub updated_by: Option<String>,
}

/// Un titulaire du rôle (carte « 6 utilisateurs » de l'éditeur).
#[derive(Debug, Serialize, Type)]
pub struct RoleMember {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
}

/// Ce que l'utilisateur peut faire sur ce rôle. `delete_refusal` : la clé du refus (rôle
/// système, encore attribué), montrée au clic sur « Supprimer ».
#[derive(Debug, Serialize, Type)]
pub struct RoleAbilities {
    pub manage: bool,
    pub update: bool,
    pub delete: bool,
    pub delete_refusal: Option<String>,
}

/// `rbac/roles/index` (S40).
#[derive(Debug, Serialize, Type)]
pub struct RolesIndexProps {
    /// La page affichée, après recherche et filtre Type.
    pub roles: PageOf<RoleSummary>,
    /// Tous les rôles : sources de « Copier un rôle existant » (M40) et compteurs du sous-titre.
    pub all: Vec<RoleSummary>,
    pub search: Option<String>,
    /// `system`, `custom`, ou `None` pour tous.
    pub kind: Option<String>,
    /// Le nombre de droits du catalogue (« 36 permissions disponibles »), jamais écrit en dur.
    #[specta(type = Number)]
    pub catalog_size: u64,
    pub can_manage: bool,
    /// « Demandes d'accès · 3 » : les demandes à traiter, pour qui peut les voir (`rbac.manage`).
    #[specta(type = Option<Number>)]
    pub pending_access_requests: Option<u64>,
}

impl PageProps for RolesIndexProps {
    const COMPONENT: &'static str = "rbac/roles/index";
}

/// `rbac/roles/edit` (S41). `sources` : les autres rôles, pour « Copier depuis un rôle » (M42).
#[derive(Debug, Serialize, Type)]
pub struct RolesEditProps {
    pub role: RoleSummary,
    /// Colonnes de la grille, dans l'ordre de la maquette.
    pub columns: Vec<GridAction>,
    pub catalog: Vec<CatalogEntry>,
    /// Les premiers titulaires ; `role.users_count` donne le total.
    pub members: Vec<RoleMember>,
    pub sources: Vec<RoleSummary>,
    pub can: RoleAbilities,
}

impl PageProps for RolesEditProps {
    const COMPONENT: &'static str = "rbac/roles/edit";
}

/// `rbac/roles/compare` (S42) : tous les rôles ; `a` et `b` sont ceux affichés.
#[derive(Debug, Serialize, Type)]
pub struct RolesCompareProps {
    pub roles: Vec<RoleSummary>,
    pub columns: Vec<GridAction>,
    pub catalog: Vec<CatalogEntry>,
    #[specta(type = Option<Number>)]
    pub a: Option<u64>,
    #[specta(type = Option<Number>)]
    pub b: Option<u64>,
}

impl PageProps for RolesCompareProps {
    const COMPONENT: &'static str = "rbac/roles/compare";
}

/// Le droit demandé, tel que l'affichent S43 et M45 (D-120) : « Journal d'audit · Voir » (clés),
/// avec son code en petit.
#[derive(Debug, Clone, Serialize, Type)]
pub struct RequestedRight {
    pub resource: String,
    pub action: String,
    pub code: String,
}

/// Un rôle que M45 peut attribuer : il contient le droit demandé.
#[derive(Debug, Clone, Serialize, Type)]
pub struct GrantableRole {
    #[specta(type = Number)]
    pub id: u64,
    pub label: String,
    #[specta(type = Number)]
    pub permissions: u64,
}

/// Une demande de S43. `screen` : le nom de l'écran demandé (clés, à joindre par « › »).
#[derive(Debug, Serialize, Type)]
pub struct AccessRequestRow {
    #[specta(type = Number)]
    pub id: u64,
    pub requester: RoleMember,
    pub right: Option<RequestedRight>,
    pub screen: Vec<String>,
    pub message: Option<String>,
    /// Les rôles actuels du demandeur.
    pub roles: Vec<String>,
    #[specta(type = String)]
    pub received_at: Timestamp,
    /// `sent`, `granted` ou `refused`.
    pub status: String,
    pub handled_by: Option<String>,
    #[specta(type = Option<String>)]
    pub handled_at: Option<Timestamp>,
    pub granted_role: Option<String>,
    pub response_message: Option<String>,
    /// M45 : les rôles qui contiennent le droit, le plus restreint d'abord (celui proposé).
    pub grantable: Vec<GrantableRole>,
}

/// Un choix du filtre « Module » (`label` : une clé).
#[derive(Debug, Serialize, Type)]
pub struct AccessResourceOption {
    pub value: String,
    pub label: String,
}

/// `rbac/access_requests/index` (S43) : l'onglet « À traiter » ou « Traitées ».
#[derive(Debug, Serialize, Type)]
pub struct AccessRequestsIndexProps {
    pub tab: String,
    pub requests: PageOf<AccessRequestRow>,
    #[specta(type = Number)]
    pub pending_count: u64,
    #[specta(type = Number)]
    pub handled_count: u64,
    pub search: Option<String>,
    pub resource: Option<String>,
    pub resources: Vec<AccessResourceOption>,
    /// `rbac.assign` en plus de `rbac.manage` : sans lui, « Accorder le rôle » est grisé (D-121).
    pub can_grant: bool,
}

impl PageProps for AccessRequestsIndexProps {
    const COMPONENT: &'static str = "rbac/access_requests/index";
}

pub fn register(contracts: &mut Contracts) {
    contracts
        .page::<RolesIndexProps>()
        .page::<RolesEditProps>()
        .page::<RolesCompareProps>()
        .add::<StoreRole>()
        .add::<UpdateRole>()
        .add::<PermissionInput>()
        .add::<DuplicateRole>()
        .add::<CompareRoles>()
        .add::<RoleFilters>()
        .page::<AccessRequestsIndexProps>()
        .add::<StoreAccessRequest>()
        .add::<GrantAccessRequest>()
        .add::<RefuseAccessRequest>()
        .add::<AccessRequestFilters>();
}
