//! Le journal tel que le lisent S50, S51 et l'export M50 : filtres, lignes et détail.

use std::collections::HashMap;

use laravel::pagination::Paginator;
use laravel::prelude::ToSpan;
use laravel::time::{Dates, Timestamp};
use serde_json::Value;

use super::contracts::{AuditActor, AuditChange, AuditDetail, AuditOption, AuditRow};
use super::events;
use super::log::AuditLogEntry;
use crate::modules::auth::{Role, User};
use crate::modules::core::authz::{CapabilityCatalog, GridAction};
use crate::modules::core::devices::device_label;
use crate::modules::core::i18n::message;
use crate::modules::core::routing::encode;
use crate::modules::teams::models::Team;

/// Lignes par page dans S50.
pub const PER_PAGE: u64 = 20;
/// Période par défaut : celle de la maquette (« 30 derniers jours »).
pub const DEFAULT_PERIOD: &str = "30";
/// Les périodes du filtre, en jours.
pub const PERIODS: [(&str, &str); 4] = [
    ("7", "audit.period.days_7"),
    ("30", "audit.period.days_30"),
    ("90", "audit.period.days_90"),
    ("365", "audit.period.days_365"),
];
/// Conservation du journal (05 §3.5) : affichée, la purge viendra avec les paramètres (LIV-6).
pub const RETENTION_MONTHS: u64 = 12;

/// Les filtres validés : `actor` est une personne, `system`, ou vide.
#[derive(Clone, Debug, Default)]
pub struct Filters {
    pub search: Option<String>,
    pub actor: String,
    pub action: String,
    pub period: String,
}

impl Filters {
    pub fn from_query(
        search: Option<String>,
        actor: Option<String>,
        action: Option<String>,
        period: Option<String>,
    ) -> Self {
        let actor = actor
            .filter(|actor| actor == "system" || actor.parse::<u64>().is_ok())
            .unwrap_or_default();
        let action = action
            .filter(|action| events::FAMILIES.iter().any(|(value, _)| value == action))
            .unwrap_or_default();
        let period = period
            .filter(|period| PERIODS.iter().any(|(value, _)| value == period))
            .unwrap_or_else(|| DEFAULT_PERIOD.to_owned());
        let search = search
            .map(|search| search.trim().to_owned())
            .filter(|search| !search.is_empty());
        Self {
            search,
            actor,
            action,
            period,
        }
    }

    /// La chaîne de requête qui garde ces filtres (`?search=…&period=30`), pour les liens du détail.
    pub fn query_string(&self) -> String {
        let mut parts = Vec::new();
        if let Some(search) = &self.search {
            parts.push(format!("search={}", encode(search)));
        }
        for (name, value) in [
            ("actor", &self.actor),
            ("action", &self.action),
            ("period", &self.period),
        ] {
            if !value.is_empty() {
                parts.push(format!("{name}={}", encode(value)));
            }
        }
        if parts.is_empty() {
            String::new()
        } else {
            format!("?{}", parts.join("&"))
        }
    }
}

fn since(period: &str) -> Timestamp {
    let days: i64 = period.parse().unwrap_or(30);
    laravel::now().minus(days.days()).timestamp()
}

/// La requête des entrées retenues par les filtres, `period` remplaçant celle des filtres.
async fn query(filters: &Filters, period: &str) -> laravel::Result<laravel::db::Builder<AuditLogEntry>> {
    let mut query = AuditLogEntry::query().filter(AuditLogEntry::occurred_at.ge(since(period)));
    match filters.actor.as_str() {
        "" => {}
        "system" => query = query.filter(AuditLogEntry::actor_id.is_null()),
        id => {
            let id: u64 = id.parse().unwrap_or_default();
            query = query.filter(AuditLogEntry::actor_id.eq(id));
        }
    }
    if !filters.action.is_empty() {
        query = query.filter(AuditLogEntry::code.is_in(events::codes_of(&filters.action)));
    }
    if let Some(search) = &filters.search {
        // Une personne (nom, adresse) qui agit ou qui est visée, ou un rôle visé.
        let people: Vec<u64> = User::query()
            .filter(User::name.contains(search) | User::email.contains(search))
            .get()
            .await?
            .into_iter()
            .map(|user| user.id)
            .collect();
        let roles: Vec<u64> = Role::query()
            .filter(Role::label.contains(search))
            .get()
            .await?
            .into_iter()
            .map(|role| role.id)
            .collect();
        // « Voir dans le journal d'audit » de S31 cherche le nom de l'équipe.
        let teams: Vec<u64> = Team::query()
            .filter(Team::name.contains(search))
            .get()
            .await?
            .into_iter()
            .map(|team| team.id)
            .collect();
        query = query.filter(
            AuditLogEntry::code.contains(search)
                | AuditLogEntry::actor_id.is_in(&people)
                | (AuditLogEntry::target_type.eq("user") & AuditLogEntry::target_id.is_in(&people))
                | (AuditLogEntry::target_type.eq("role") & AuditLogEntry::target_id.is_in(&roles))
                | (AuditLogEntry::target_type.eq("team") & AuditLogEntry::target_id.is_in(&teams)),
        );
    }
    Ok(query
        .order_by(AuditLogEntry::occurred_at.desc())
        .order_by(AuditLogEntry::id.desc()))
}

/// La page de S50.
pub async fn page(filters: &Filters) -> laravel::Result<Paginator<AuditLogEntry>> {
    Ok(query(filters, &filters.period)
        .await?
        .paginate(PER_PAGE)
        .await?
        .with_query_string())
}

/// Toutes les entrées retenues, pour l'export.
pub async fn all(filters: &Filters) -> laravel::Result<Vec<AuditLogEntry>> {
    query(filters, &filters.period).await?.get().await
}

/// Le nombre d'entrées de chaque période, les autres filtres gardés (M50).
pub async fn counts(filters: &Filters) -> laravel::Result<Vec<(String, u64)>> {
    let mut counts = Vec::new();
    for (period, _) in PERIODS {
        counts.push((period.to_owned(), query(filters, period).await?.count().await?));
    }
    Ok(counts)
}

/// « Tous les acteurs », « Système », puis les personnes qui ont agi, par nom.
pub async fn actor_options() -> laravel::Result<Vec<AuditOption>> {
    let ids: Vec<i64> = laravel::db::table("audit_logs")
        .select(["actor_id"])
        .distinct()
        .filter(laravel::db::col("actor_id").is_not_null())
        .pluck("actor_id")
        .await?;
    let ids: Vec<u64> = ids.into_iter().filter_map(|id| u64::try_from(id).ok()).collect();
    let mut people = if ids.is_empty() {
        Vec::new()
    } else {
        User::query().filter(User::id.is_in(&ids)).get().await?
    };
    people.sort_by_key(|user| user.name.to_lowercase());
    let mut options = vec![
        AuditOption {
            value: String::new(),
            label: "audit.filter.all_actors".to_owned(),
        },
        AuditOption {
            value: "system".to_owned(),
            label: "audit.actor.system".to_owned(),
        },
    ];
    options.extend(people.into_iter().map(|user| AuditOption {
        value: user.id.to_string(),
        label: user.name,
    }));
    Ok(options)
}

pub fn action_options() -> Vec<AuditOption> {
    std::iter::once(AuditOption {
        value: String::new(),
        label: "audit.filter.all_actions".to_owned(),
    })
    .chain(events::FAMILIES.iter().map(|(value, label)| AuditOption {
        value: (*value).to_owned(),
        label: (*label).to_owned(),
    }))
    .collect()
}

pub fn period_options() -> Vec<AuditOption> {
    PERIODS
        .iter()
        .map(|(value, label)| AuditOption {
            value: (*value).to_owned(),
            label: (*label).to_owned(),
        })
        .collect()
}

/// Les personnes et les rôles cités par des entrées, lus en deux requêtes.
pub struct Names {
    users: HashMap<u64, User>,
    roles: HashMap<u64, Role>,
    teams: HashMap<u64, Team>,
}

impl Names {
    pub async fn of(entries: &[&AuditLogEntry]) -> laravel::Result<Self> {
        let entries = entries.iter().copied();
        let mut user_ids: Vec<u64> = entries.clone().filter_map(|entry| entry.actor_id).collect();
        user_ids.extend(
            entries
                .clone()
                .filter(|entry| entry.target_type.as_deref() == Some("user"))
                .filter_map(|entry| entry.target_id),
        );
        let role_ids: Vec<u64> = entries
            .clone()
            .filter(|entry| entry.target_type.as_deref() == Some("role"))
            .filter_map(|entry| entry.target_id)
            .collect();
        let team_ids: Vec<u64> = entries
            .filter(|entry| entry.target_type.as_deref() == Some("team"))
            .filter_map(|entry| entry.target_id)
            .collect();
        user_ids.sort_unstable();
        user_ids.dedup();
        let users = if user_ids.is_empty() {
            Vec::new()
        } else {
            User::query().filter(User::id.is_in(&user_ids)).get().await?
        };
        let roles = if role_ids.is_empty() {
            Vec::new()
        } else {
            Role::query().filter(Role::id.is_in(&role_ids)).get().await?
        };
        let teams = if team_ids.is_empty() {
            Vec::new()
        } else {
            Team::query().filter(Team::id.is_in(&team_ids)).get().await?
        };
        Ok(Self {
            users: users.into_iter().map(|user| (user.id, user)).collect(),
            roles: roles.into_iter().map(|role| (role.id, role)).collect(),
            teams: teams.into_iter().map(|team| (team.id, team)).collect(),
        })
    }

    pub fn actor(&self, entry: &AuditLogEntry) -> AuditActor {
        match entry.actor_id {
            Some(id) => match self.users.get(&id) {
                Some(user) => AuditActor {
                    kind: "user".to_owned(),
                    name: user.name.clone(),
                    avatar_url: user.avatar_path.as_ref().map(|path| format!("/storage/{path}")),
                },
                None => unknown(),
            },
            // Un échec de connexion n'a pas d'auteur connu ; le reste vient du système.
            None if entry.code == "auth.login_failed" => unknown(),
            None => AuditActor {
                kind: "system".to_owned(),
                name: "audit.actor.system".to_owned(),
                avatar_url: None,
            },
        }
    }

    /// Le nom de la cible : la personne ou le rôle, ou le libellé gardé dans l'entrée quand
    /// le rôle a été supprimé.
    pub fn target(&self, entry: &AuditLogEntry) -> Option<String> {
        let id = entry.target_id?;
        match entry.target_type.as_deref()? {
            "user" => self.users.get(&id).map(|user| user.name.clone()),
            "role" => self.roles.get(&id).map(|role| role.label.clone()).or_else(|| {
                text(&entry.after, "label")
                    .or_else(|| text(&entry.before, "label"))
                    .map(str::to_owned)
            }),
            // Une équipe supprimée garde le nom inscrit dans l'entrée.
            "team" => self.teams.get(&id).map(|team| team.name.clone()).or_else(|| {
                text(&entry.after, "name")
                    .or_else(|| text(&entry.before, "name"))
                    .map(str::to_owned)
            }),
            _ => None,
        }
    }
}

fn unknown() -> AuditActor {
    AuditActor {
        kind: "unknown".to_owned(),
        name: "audit.actor.unknown".to_owned(),
        avatar_url: None,
    }
}

fn text<'a>(value: &'a Option<Value>, key: &str) -> Option<&'a str> {
    value.as_ref()?.get(key)?.as_str()
}

/// « Kofi a ouvert une session » : la cible n'est pas répétée quand c'est l'acteur lui-même.
fn acts_on_self(entry: &AuditLogEntry) -> bool {
    entry.target_type.as_deref() == Some("user") && entry.target_id.is_some() && entry.target_id == entry.actor_id
}

/// Une ligne de S50.
pub fn row(entry: &AuditLogEntry, names: &Names, filters: &Filters) -> AuditRow {
    let event = events::of(&entry.code);
    AuditRow {
        id: entry.id,
        occurred_at: entry.occurred_at,
        actor: names.actor(entry),
        icon: event.icon.to_owned(),
        phrase: event.phrase.to_owned(),
        target: (!acts_on_self(entry)).then(|| names.target(entry)).flatten(),
        tone: event.tone.code().to_owned(),
        ip_address: entry.ip_address.clone(),
        url: format!("/admin/audit/{}{}", entry.id, filters.query_string()),
    }
}

/// « A-20261218-0412 ».
pub fn reference(entry: &AuditLogEntry) -> String {
    format!("A-{}-{:04}", entry.occurred_at.format("%Y%m%d"), entry.id % 10_000)
}

/// Les champs dont la valeur est un secret : jamais montrés, même s'ils ont été journalisés.
fn is_secret(field: &str) -> bool {
    ["password", "token", "secret", "hash", "code"]
        .iter()
        .any(|word| field.contains(word))
}

/// Le libellé d'un champ connu (clé), sinon son nom tel quel.
fn field_label(field: &str) -> String {
    match field {
        "label" => "audit.field.label",
        "requires_two_factor" => "audit.field.requires_two_factor",
        "permissions" => "audit.field.permissions",
        "first_name" => "audit.field.first_name",
        "last_name" => "audit.field.last_name",
        "email" => "audit.field.email",
        "phone" => "audit.field.phone",
        "locale" => "audit.field.locale",
        "timezone" => "audit.field.timezone",
        "reason" => "audit.field.reason",
        "ends_at" => "audit.field.ends_at",
        "closed" => "audit.field.closed",
        "role" => "audit.field.role",
        "roles" => "audit.field.roles",
        "method" => "audit.field.method",
        "client" => "audit.field.client",
        "notified" => "audit.field.notified",
        "message" => "audit.field.message",
        "name" => "audit.field.name",
        "description" => "audit.field.description",
        "icon" => "audit.field.icon",
        "default_role" => "audit.field.default_role",
        "lead" => "audit.field.lead",
        "member" => "audit.field.member",
        "members" => "audit.field.members",
        _ => return field.to_owned(),
    }
    .to_owned()
}

fn display(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::Bool(true) => Some("audit.value.yes".to_owned()),
        Value::Bool(false) => Some("audit.value.no".to_owned()),
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Array(items) => Some(items.iter().filter_map(display).collect::<Vec<_>>().join(", ")),
        Value::Object(_) => Some(value.to_string()),
    }
}

/// La valeur d'un droit dans un rôle : « Non », « Oui » (droit sans portée), ou sa portée.
fn right_value(code: Option<&str>, scoped: bool) -> Option<String> {
    Some(
        match code? {
            "none" => "audit.value.no",
            _ if !scoped => "audit.value.yes",
            "own" => "users.scope.own",
            "team" => "users.scope.team",
            _ => "users.scope.all",
        }
        .to_owned(),
    )
}

fn column_label(action: GridAction) -> Option<&'static str> {
    Some(match action {
        GridAction::View => "users.grid_column.view",
        GridAction::Create => "users.grid_column.create",
        GridAction::Update => "users.grid_column.update",
        GridAction::Delete => "users.grid_column.delete",
        GridAction::Export => "users.grid_column.export",
        GridAction::Approve => "users.grid_column.approve",
        GridAction::Other => return None,
    })
}

/// Ce qui a changé entre `before` et `after` : les droits d'un rôle un par un (« Factures ·
/// Approuver »), puis les autres champs ; les secrets sont masqués.
pub fn changes(entry: &AuditLogEntry, catalog: &CapabilityCatalog) -> Vec<AuditChange> {
    let empty = serde_json::Map::new();
    let before = entry.before.as_ref().and_then(Value::as_object).unwrap_or(&empty);
    let after = entry.after.as_ref().and_then(Value::as_object).unwrap_or(&empty);
    let mut changes = Vec::new();

    let rights = |side: &serde_json::Map<String, Value>| {
        side.get("rights")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default()
    };
    let (rights_before, rights_after) = (rights(before), rights(after));
    for spec in catalog.specs() {
        let (was, now) = (
            rights_before.get(spec.name).and_then(Value::as_str),
            rights_after.get(spec.name).and_then(Value::as_str),
        );
        if was.is_none() && now.is_none() {
            continue;
        }
        let scoped = spec.scopes.len() > 1;
        changes.push(AuditChange {
            field: vec![
                spec.resource.to_owned(),
                column_label(spec.action).unwrap_or(spec.label).to_owned(),
            ],
            before: right_value(was, scoped),
            after: right_value(now, scoped),
        });
    }

    let mut fields: Vec<&String> = before
        .keys()
        .chain(after.keys())
        // `user_id` repère le compte d'un membre ; son nom est dans `member`.
        .filter(|field| *field != "rights" && *field != "user_id")
        .collect();
    fields.sort();
    fields.dedup();
    for field in fields {
        let (was, now) = (before.get(field.as_str()), after.get(field.as_str()));
        if was == now {
            continue;
        }
        let masked = || Some("audit.value.hidden".to_owned());
        let secret = is_secret(field);
        changes.push(AuditChange {
            field: vec![field_label(field)],
            before: was.and_then(|value| if secret { masked() } else { display(value) }),
            after: now.and_then(|value| if secret { masked() } else { display(value) }),
        });
    }
    changes
}

/// Le panneau S51 de l'entrée.
pub fn detail(entry: &AuditLogEntry, names: &Names, catalog: &CapabilityCatalog, filters: &Filters) -> AuditDetail {
    let event = events::of(&entry.code);
    let target = names.target(entry);
    let (resource, open_label, open_url) = match (entry.target_type.as_deref(), entry.target_id, &target) {
        (Some("role"), Some(id), Some(name)) => (
            Some(message("audit.resource.role", &[("name", name)])),
            names
                .roles
                .contains_key(&id)
                .then(|| message("audit.detail.open_role", &[("name", name)])),
            names.roles.contains_key(&id).then(|| format!("/admin/roles/{id}/edit")),
        ),
        (Some("team"), Some(id), Some(name)) => (
            Some(message("audit.resource.team", &[("name", name)])),
            names
                .teams
                .contains_key(&id)
                .then(|| message("audit.detail.open_team", &[("name", name)])),
            names.teams.contains_key(&id).then(|| format!("/admin/teams/{id}")),
        ),
        (Some("user"), Some(id), Some(name)) => (
            Some(message("audit.resource.user", &[("name", name)])),
            Some(message("audit.detail.open_user", &[("name", name)])),
            Some(format!("/admin/users/{id}")),
        ),
        _ => (None, None, None),
    };
    AuditDetail {
        id: entry.id,
        reference: reference(entry),
        title: event.title.to_owned(),
        icon: event.icon.to_owned(),
        actor: names.actor(entry),
        occurred_at: entry.occurred_at,
        ip_address: entry.ip_address.clone(),
        device: entry.user_agent.as_deref().map(|agent| device_label(Some(agent))),
        resource,
        changes: changes(entry, catalog),
        open_label,
        open_url,
        close_url: format!("/admin/audit{}", filters.query_string()),
    }
}
