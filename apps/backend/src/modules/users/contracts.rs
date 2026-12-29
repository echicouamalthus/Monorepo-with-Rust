//! Contrats du module `users` (voir `core::contracts`).

use serde::{Deserialize, Serialize};
use specta::Type;
use specta_typescript::Number;

use super::models::InvitationStatus;
use super::validators::{
    AcceptInvitation, AssignRole, BulkAssignRole, BulkDeactivateUsers, BulkSuspendUsers, InvitationFilters,
    InviteEntry, InviteUsers, PeopleLookup, ResetUserPassword, SuspendUser, UpdateProfile, UserFilters,
};
use crate::modules::auth::UserStatus;
use crate::modules::auth::contracts::SharedUser;
use crate::modules::core::authz::GridAction;
use crate::modules::core::contracts::{Contracts, PageOf, PageProps};

/// Un rôle dans une liste de cases à cocher.
#[derive(Debug, Serialize, Type)]
pub struct RoleOption {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub label: String,
    pub description: Option<String>,
    pub is_super: bool,
}

/// Un rôle affiché sur une ligne d'utilisateur.
#[derive(Debug, Serialize, Type)]
pub struct RoleBadge {
    #[specta(type = Number)]
    pub id: u64,
    pub label: String,
    pub is_super: bool,
    /// Rôle système (D-089) : cadenas dans l'étiquette.
    pub is_system: bool,
}

#[derive(Debug, Serialize, Type)]
pub struct UserRow {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub email: String,
    pub roles: Vec<RoleBadge>,
    pub avatar_url: Option<String>,
    /// L'équipe affichée : celle qu'il dirige, sinon la plus ancienne.
    pub team: Option<String>,
    /// Ses autres équipes actives : le « +N » et son infobulle « Aussi dans : … ».
    pub other_teams: Vec<String>,
    pub status: UserStatus,
    /// ISO 8601 ; `null` : jamais connecté.
    #[specta(type = Option<String>)]
    pub last_login_at: Option<laravel::time::Timestamp>,
}

/// Une case d'un filtre à choix multiple (« Filtre Rôles », statuts, équipes) et son nombre de
/// comptes. `label` est le libellé saisi d'un rôle, ou une clé (statuts).
#[derive(Debug, Serialize, Type)]
pub struct CountedOption {
    pub value: String,
    pub label: String,
    #[specta(type = Number)]
    pub count: u64,
}

/// Un choix de filtre envoyé par le serveur (D-105) ; `label` est une clé.
#[derive(Debug, Serialize, Type)]
pub struct FilterOption {
    pub value: String,
    pub label: String,
}

/// Chiffres d'en-tête et indicateurs de S20.
#[derive(Debug, Serialize, Type)]
pub struct UserStats {
    #[specta(type = Number)]
    pub accounts: u64,
    #[specta(type = Number)]
    pub roles: u64,
    /// Maquette jusqu'à U4 (D-116).
    #[specta(type = Number)]
    pub teams: u64,
    #[specta(type = Number)]
    pub active: u64,
    #[specta(type = Number)]
    pub active_this_month: u64,
    #[specta(type = Number)]
    pub pending_invitations: u64,
    /// Âge en jours de la plus ancienne invitation en attente.
    #[specta(type = Option<Number>)]
    pub oldest_invitation_days: Option<u64>,
    #[specta(type = Number)]
    pub suspended: u64,
    /// Suspensions en cours qui se lèveront seules (date de fin).
    #[specta(type = Number)]
    pub suspended_auto: u64,
    /// Maquette jusqu'à la double authentification (D-116).
    #[specta(type = Number)]
    pub without_mfa: u64,
}

/// Une colonne reconnue du fichier (S26 « Colonnes ») ; `field` est une clé. `ok` : aucune
/// ligne n'a été ignorée à cause d'elle.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ImportColumn {
    pub source: String,
    pub field: String,
    pub ok: bool,
}

/// Une ligne ignorée et son motif (clé avec ses valeurs).
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ImportIgnored {
    #[specta(type = Number)]
    pub line: u64,
    pub reason: String,
}

/// Le flash `import_preview` : S26 à l'étape « Vérification ».
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ImportPreview {
    pub file_name: String,
    #[specta(type = Number)]
    pub lines: u64,
    #[specta(type = Number)]
    pub size_kb: u64,
    pub columns: Vec<ImportColumn>,
    #[specta(type = Number)]
    pub ready: u64,
    pub ignored: Vec<ImportIgnored>,
}

/// Le flash `import_result` : le toast « Import terminé » (E22) et son rapport.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ImportResult {
    #[specta(type = Number)]
    pub created: u64,
    /// `invite` ou `silent`.
    pub mode: String,
    pub ignored: Vec<ImportIgnored>,
}

/// Le chiffre affiché à côté d'un onglet du module (« Invitations · 4 »).
#[derive(Debug, Serialize, Type)]
pub struct TabCount {
    pub route: String,
    #[specta(type = Number)]
    pub count: u64,
}

/// Une valeur de liste de référence, dans les deux langues (D-035) : le front affiche celle
/// de la langue courante, sans recharger la page.
#[derive(Debug, Serialize, Type)]
pub struct ReferenceOption {
    pub value: String,
    pub label_fr: String,
    pub label_en: String,
}

/// Un onglet de la fiche, envoyé par le serveur (D-105) ; `label` est une clé.
#[derive(Debug, Serialize, Type)]
pub struct FileTab {
    pub label: String,
    pub href: String,
    pub active: bool,
}

/// Ce que l'utilisateur connecté peut faire sur la fiche ouverte.
#[derive(Debug, Serialize, Type)]
pub struct FileAbilities {
    pub update: bool,
    pub suspend: bool,
    pub assign_roles: bool,
    /// M23 : compte actif, autre que le sien.
    pub reset_password: bool,
    /// M64 et la case de M23 (D-121) : `users.reset_two_factor`, ni soi-même, ni un super-admin
    /// sauf par un super-admin.
    pub reset_two_factor: bool,
}

/// Bandeau E21 d'un compte suspendu ou désactivé.
#[derive(Debug, Serialize, Type)]
pub struct StatusBanner {
    pub status: UserStatus,
    #[specta(type = String)]
    pub since: laravel::time::Timestamp,
    pub by: Option<String>,
    pub reason: ReferenceOption,
    /// Réactivation automatique prévue (suspension seulement).
    #[specta(type = Option<String>)]
    pub ends_at: Option<laravel::time::Timestamp>,
    pub comment: Option<String>,
}

/// Une session web ou un appareil mobile connecté (jeton).
#[derive(Debug, Serialize, Type)]
pub struct DeviceSession {
    /// Id de la session web ; `null` pour un appareil mobile (il se ferme avec « toutes »).
    pub id: Option<String>,
    /// `web` ou `mobile`.
    pub kind: String,
    /// « Chrome · Windows », ou le nom de l'appareil.
    pub device: String,
    pub ip_address: Option<String>,
    /// Ville de l'adresse IP, quand elle est connue.
    pub city: Option<String>,
    #[specta(type = Option<String>)]
    pub opened_at: Option<laravel::time::Timestamp>,
    #[specta(type = Option<String>)]
    pub last_active_at: Option<laravel::time::Timestamp>,
    /// La session de cette requête.
    pub current: bool,
}

/// En-tête, bandeau, onglets et carte latérale, communs aux onglets de la fiche (S21 à S24).
#[derive(Debug, Serialize, Type)]
pub struct UserFile {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub first_name: String,
    pub email: String,
    pub status: UserStatus,
    pub roles: Vec<RoleBadge>,
    /// Photo de profil ; null : les initiales.
    pub avatar_url: Option<String>,
    #[specta(type = String)]
    pub member_since: laravel::time::Timestamp,
    #[specta(type = Option<String>)]
    pub last_login_at: Option<laravel::time::Timestamp>,
    pub banner: Option<StatusBanner>,
    pub sessions: Vec<DeviceSession>,
    pub tabs: Vec<FileTab>,
    pub can: FileAbilities,
    /// Les choix de M21, quand « Suspendre » est proposé.
    pub suspension: Option<SuspensionOptions>,
    /// L'utilisateur connecté regarde sa propre fiche.
    pub is_me: bool,
    /// Mon profil (S60) : la fiche de soi-même sous `/account`.
    pub account: bool,
    /// `/admin/users/{id}` ou `/account` : la base des onglets et des actions de la fiche.
    pub base_url: String,
    /// Son équipe (maquette jusqu'à U4, D-116).
    pub team: Option<FileTeam>,
    /// Double authentification active (D-034).
    pub mfa_enabled: bool,
    /// Le rôle qui exige la 2FA (D-117) : elle ne peut alors pas être désactivée (M62).
    pub two_factor_required_by: Option<String>,
    /// « Changé il y a N jours » ; `null` sans mot de passe (invitation en attente).
    #[specta(type = Option<Number>)]
    pub password_age_days: Option<i64>,
}

/// L'équipe affichée dans l'en-tête et la carte latérale.
#[derive(Debug, Serialize, Type)]
pub struct FileTeam {
    pub name: String,
    pub lead: bool,
    /// Le rôle par défaut de l'équipe, que S28 marque « Hérité ».
    pub inherited_role: Option<String>,
}

/// Une équipe de l'onglet Équipes.
#[derive(Debug, Serialize, Type)]
pub struct TeamMembershipRow {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    /// La fiche de l'équipe (S31).
    pub href: String,
    #[specta(type = Number)]
    pub members: u64,
    pub lead: bool,
    /// Date ISO du début de la responsabilité.
    pub since: Option<String>,
    pub inherited_role: Option<String>,
}

/// Les champs personnalisés de S21 · Profil, en lecture seule jusqu'aux référentiels de champs.
#[derive(Debug, Serialize, Type)]
pub struct CustomFields {
    pub employee_number: String,
    #[specta(type = String)]
    pub hired_on: laravel::time::Timestamp,
    pub emergency_contact: Option<String>,
}

/// Les valeurs du formulaire M28.
#[derive(Debug, Serialize, Type)]
pub struct ProfileValues {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub locale: Option<String>,
    pub timezone: Option<String>,
    #[specta(type = Option<Number>)]
    pub job_title_id: Option<u64>,
    #[specta(type = Option<Number>)]
    pub site_id: Option<u64>,
    #[specta(type = Option<Number>)]
    pub manager_id: Option<u64>,
}

/// La carte « Compte », en lecture seule.
#[derive(Debug, Serialize, Type)]
pub struct AccountFacts {
    /// `USR-0042` : l'id mis en forme (05 §3.2).
    pub internal_id: String,
    #[specta(type = String)]
    pub created_at: laravel::time::Timestamp,
    /// L'auteur de l'invitation, quand le compte a été invité.
    pub created_by: Option<String>,
    pub invited: bool,
    #[specta(type = Option<String>)]
    pub invitation_accepted_at: Option<laravel::time::Timestamp>,
    /// Clé de la méthode de connexion.
    pub login_method: String,
}

/// Les listes du formulaire, toutes venues du serveur (D-105).
#[derive(Debug, Serialize, Type)]
pub struct ProfileOptions {
    pub job_titles: Vec<ReferenceOption>,
    pub sites: Vec<ReferenceOption>,
    pub managers: Vec<FilterOption>,
    pub locales: Vec<FilterOption>,
    pub timezones: Vec<FilterOption>,
}

/// Un rôle attribué (S28).
#[derive(Debug, Serialize, Type)]
pub struct AssignedRole {
    #[specta(type = Number)]
    pub id: u64,
    pub label: String,
    pub description: Option<String>,
    pub is_super: bool,
    #[specta(type = Option<String>)]
    pub assigned_at: Option<laravel::time::Timestamp>,
    pub assigned_by: Option<String>,
    /// Ses droits, pour dire ce que son retrait fait perdre (M25).
    pub capabilities: Vec<String>,
}

/// Un rôle proposé par M24, avec ses droits.
#[derive(Debug, Serialize, Type)]
pub struct RoleChoice {
    #[specta(type = Number)]
    pub id: u64,
    pub label: String,
    pub description: Option<String>,
    pub capabilities: Vec<String>,
}

/// Le nom affichable d'un droit : ressource et colonne de la grille, ou son libellé (`other`).
#[derive(Debug, Serialize, Type)]
pub struct CapabilityLabel {
    pub name: String,
    pub resource: String,
    pub action: GridAction,
    pub label: String,
}

/// Une équipe proposée par « Ajouter à une équipe » : son rôle par défaut et les droits qu'il
/// apporterait.
#[derive(Debug, Serialize, Type)]
pub struct TeamChoice {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    pub default_role: Option<String>,
    pub gained: Vec<String>,
}

/// Une case de la grille : `granted` vaut `null` quand aucun droit n'existe pour cette colonne.
#[derive(Debug, Serialize, Type)]
pub struct GridCell {
    pub action: GridAction,
    pub granted: Option<bool>,
}

/// Un « autre droit » d'une ressource : sa clé de libellé et s'il est accordé.
#[derive(Debug, Serialize, Type)]
pub struct GridOther {
    pub label: String,
    pub granted: bool,
}

/// Une ressource (ligne) de la grille des permissions effectives.
#[derive(Debug, Serialize, Type)]
pub struct GridResource {
    pub label: String,
    pub hint: String,
    pub cells: Vec<GridCell>,
    /// Les droits qui n'entrent dans aucune colonne (D-111), accordés ou non.
    pub others: Vec<GridOther>,
    /// `own`, `team`, `all`, ou `none` quand rien n'est accordé.
    pub scope: String,
}

#[derive(Debug, Serialize, Type)]
pub struct GridGroup {
    pub label: String,
    pub resources: Vec<GridResource>,
}

/// La grille S28 (D-111) : colonnes dans l'ordre de la maquette.
#[derive(Debug, Serialize, Type)]
pub struct PermissionGrid {
    pub columns: Vec<GridAction>,
    pub groups: Vec<GridGroup>,
}

/// Une tentative de connexion (historique de S23).
#[derive(Debug, Serialize, Type)]
pub struct LoginAttempt {
    #[specta(type = String)]
    pub at: laravel::time::Timestamp,
    pub device: String,
    pub ip_address: Option<String>,
    pub city: Option<String>,
    pub success: bool,
    /// Réussie avec la double authentification.
    pub mfa: bool,
    /// Clé du motif d'échec.
    pub reason: Option<String>,
}

/// Une ligne de l'onglet Activité ; `message` est une clé avec ses valeurs (D-036).
#[derive(Debug, Serialize, Type)]
pub struct ActivityEntry {
    #[specta(type = Number)]
    pub id: u64,
    /// `login`, `account`, `role` ou `security` : choisit l'icône.
    pub kind: String,
    pub message: String,
    pub actor: Option<String>,
    #[specta(type = String)]
    pub at: laravel::time::Timestamp,
}

/// L'admin qui agit au nom de l'utilisateur connecté (prop partagée `impersonation`).
#[derive(Debug, Serialize, Type)]
pub struct Impersonation {
    pub impersonator: SharedUser,
    /// Début de l'impersonation (« depuis 10:14 »), horodatage RFC 3339.
    pub started_at: Option<String>,
}

#[derive(Debug, Serialize, Type)]
pub struct UsersIndexProps {
    pub users: PageOf<UserRow>,
    pub search: Option<String>,
    /// Ids des rôles cochés, en texte ; vide : tous les rôles.
    pub selected_roles: Vec<String>,
    /// Codes des statuts cochés ; vide : tous les statuts.
    pub selected_statuses: Vec<String>,
    pub role_options: Vec<CountedOption>,
    pub status_options: Vec<CountedOption>,
    /// Ids des équipes cochées, en texte ; vide : toutes les équipes.
    pub selected_teams: Vec<String>,
    /// Les équipes actives (filtre, S25 et M29).
    pub team_options: Vec<CountedOption>,
    pub stats: UserStats,
    pub tab_counts: Vec<TabCount>,
    #[specta(type = Number)]
    pub me: u64,
    /// Les rôles proposés par S25.
    pub roles: Vec<RoleOption>,
    /// Validité d'une invitation, en jours (D-050).
    #[specta(type = Number)]
    pub ttl_days: i64,
    /// Indicatif proposé devant les téléphones de S25 (« +225 »).
    pub phone_prefix: String,
    /// Les choix de « Suspendre » (M29), comme M21.
    pub suspension: SuspensionOptions,
    /// Les motifs de « Désactiver » (Référentiels › Motifs de départ).
    pub departure_reasons: Vec<ReferenceOption>,
    /// « Télécharger le modèle CSV » : en-tête et une ligne d'exemple tirée des référentiels.
    pub import_template: String,
}

impl PageProps for UsersIndexProps {
    const COMPONENT: &'static str = "users/users/index";
}

/// Une ligne de S27. `status` tient compte de la date : une invitation échue s'affiche
/// « Expirée » avant même le passage de la tâche planifiée.
#[derive(Debug, Serialize, Type)]
pub struct InvitationRow {
    #[specta(type = Number)]
    pub id: u64,
    #[specta(type = Number)]
    pub user_id: u64,
    pub email: String,
    pub invited_by: Option<String>,
    pub roles: Vec<RoleBadge>,
    #[specta(type = String)]
    pub sent_at: laravel::time::Timestamp,
    #[specta(type = String)]
    pub expires_at: laravel::time::Timestamp,
    pub status: InvitationStatus,
    /// En attente ou expirée, et pas déjà remplacée.
    pub can_resend: bool,
    pub can_revoke: bool,
}

#[derive(Debug, Serialize, Type)]
pub struct InvitationCounts {
    #[specta(type = Number)]
    pub pending: u64,
    #[specta(type = Number)]
    pub expired: u64,
}

/// S27 · Invitations (onglet de « Utilisateurs »).
#[derive(Debug, Serialize, Type)]
pub struct UsersInvitationsProps {
    pub invitations: PageOf<InvitationRow>,
    pub search: Option<String>,
    pub status: String,
    /// Le premier choix est « En attente et expirées ».
    pub status_options: Vec<FilterOption>,
    pub counts: InvitationCounts,
    pub tab_counts: Vec<TabCount>,
    #[specta(type = Number)]
    pub ttl_days: i64,
    /// Indicatif et équipes actives proposés par S25.
    pub phone_prefix: String,
    pub teams: Vec<CountedOption>,
    /// Les rôles proposés par S25, ouvert depuis cet onglet aussi.
    pub roles: Vec<RoleOption>,
}

impl PageProps for UsersInvitationsProps {
    const COMPONENT: &'static str = "users/invitations/index";
}

/// S05 : accepter une invitation. Le prénom et le nom sont pré-remplis (D-113).
#[derive(Debug, Serialize, Type)]
pub struct AcceptInvitationProps {
    pub token: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub inviter: Option<String>,
    pub roles: Vec<String>,
    #[specta(type = String)]
    pub expires_at: laravel::time::Timestamp,
}

impl PageProps for AcceptInvitationProps {
    const COMPONENT: &'static str = "users/invitations/accept";
}

/// E23 : invitation expirée, révoquée, déjà acceptée ou inconnue. `reason` est une clé.
#[derive(Debug, Serialize, Type)]
pub struct InvalidInvitationProps {
    pub reason: String,
    pub email: Option<String>,
}

impl PageProps for InvalidInvitationProps {
    const COMPONENT: &'static str = "users/invitations/invalid";
}

/// S21 · Profil. Aucune prop ne s'appelle `user` : elle écraserait la prop partagée.
#[derive(Debug, Serialize, Type)]
pub struct UsersShowProps {
    pub file: UserFile,
    pub profile: ProfileValues,
    pub options: ProfileOptions,
    pub account: AccountFacts,
    pub custom_fields: CustomFields,
}

impl PageProps for UsersShowProps {
    const COMPONENT: &'static str = "users/users/show";
}

/// S28 · Rôles et permissions.
#[derive(Debug, Serialize, Type)]
pub struct UsersRolesProps {
    pub file: UserFile,
    pub assigned: Vec<AssignedRole>,
    /// Les rôles qu'on peut encore ajouter (M24).
    pub role_options: Vec<RoleChoice>,
    pub capability_labels: Vec<CapabilityLabel>,
    pub grid: PermissionGrid,
}

impl PageProps for UsersRolesProps {
    const COMPONENT: &'static str = "users/users/roles";
}

/// S21 · Équipes.
#[derive(Debug, Serialize, Type)]
pub struct UsersTeamsProps {
    pub file: UserFile,
    pub teams: Vec<TeamMembershipRow>,
    /// Les droits de celui qui regarde : faire entrer dans une équipe (`teams.manage_members`),
    /// en responsable (`teams.update`), ouvrir la fiche d'une équipe (`teams.view`).
    pub can_join: bool,
    pub can_lead: bool,
    pub can_view_team: bool,
    pub team_options: Vec<TeamChoice>,
    pub capability_labels: Vec<CapabilityLabel>,
}

impl PageProps for UsersTeamsProps {
    const COMPONENT: &'static str = "users/users/teams";
}

/// S23 · Sessions.
#[derive(Debug, Serialize, Type)]
pub struct UsersSessionsProps {
    pub file: UserFile,
    pub history: Vec<LoginAttempt>,
}

impl PageProps for UsersSessionsProps {
    const COMPONENT: &'static str = "users/users/sessions";
}

/// S24 · Activité.
#[derive(Debug, Serialize, Type)]
pub struct UsersActivityProps {
    pub file: UserFile,
    pub filter: String,
    pub filter_options: Vec<FilterOption>,
    pub entries: Vec<ActivityEntry>,
    #[specta(type = Number)]
    pub total: u64,
}

impl PageProps for UsersActivityProps {
    const COMPONENT: &'static str = "users/users/activity";
}

/// Les choix de M21.
#[derive(Debug, Serialize, Type)]
pub struct SuspensionOptions {
    pub reasons: Vec<ReferenceOption>,
    /// `manual`, puis les délais proposés (`users.suspend.after_days?days=30`).
    pub reactivations: Vec<FilterOption>,
}

/// Un compte trouvé par la recherche Ctrl K (`GET /admin/users/lookup?q=`).
#[derive(Debug, Serialize, Type)]
pub struct PersonHit {
    #[specta(type = Number)]
    pub id: u64,
    pub name: String,
    /// Clé du statut (`users.status.suspended`).
    pub status_label: String,
    pub team: Option<String>,
    /// La fiche du compte.
    pub href: String,
}

pub fn register(contracts: &mut Contracts) {
    contracts
        .page::<UsersIndexProps>()
        .page::<UsersInvitationsProps>()
        .page::<AcceptInvitationProps>()
        .page::<InvalidInvitationProps>()
        .page::<UsersShowProps>()
        .page::<UsersTeamsProps>()
        .page::<UsersRolesProps>()
        .page::<UsersSessionsProps>()
        .page::<UsersActivityProps>()
        .add::<Impersonation>()
        .add::<InviteUsers>()
        .add::<InviteEntry>()
        .add::<InvitationFilters>()
        .add::<AcceptInvitation>()
        .add::<ResetUserPassword>()
        .add::<UpdateProfile>()
        .add::<SuspendUser>()
        .add::<AssignRole>()
        .add::<BulkAssignRole>()
        .add::<BulkSuspendUsers>()
        .add::<BulkDeactivateUsers>()
        .add::<ImportPreview>()
        .add::<ImportResult>()
        .add::<UserFilters>()
        .add::<PersonHit>()
        .add::<PeopleLookup>();
}
