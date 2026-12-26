use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::UserStatus;
use crate::modules::auth::contracts::IssuedPasswords;
use crate::modules::auth::{Role, User};
use crate::modules::core::audit::Origin;
use crate::modules::core::contracts;
use crate::modules::core::i18n::message;
use crate::modules::settings::{ReferenceList, ReferenceValue};
use crate::modules::users::actions::invite_users::{self, Outcome};
use crate::modules::users::actions::update_profile;
use crate::modules::users::contracts::{
    AccountFacts, CountedOption, CustomFields, FilterOption, ProfileOptions, ProfileValues, ReferenceOption,
    RoleOption, UserFile, UsersIndexProps, UsersShowProps,
};
use crate::modules::users::mockup;
use crate::modules::users::models::{INVITATION_TTL_DAYS, Invitation, UserProfile};
use crate::modules::users::policies::UserPolicy;
use crate::modules::users::queries::user_file::{self, Tab, reference_option};
use crate::modules::users::queries::{list_users, user_stats};
use crate::modules::users::transformers::{role_transformer, user_transformer};
use crate::modules::users::validators::{InviteUsers, UpdateProfile, UserFilters};

/// `GET /admin/users`
pub async fn index(
    Authenticated(me): Authenticated<User>,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<Page> {
    me.authorize(UserPolicy::view_any, ()).await?;

    let requested_roles = filters.role_ids();
    // Un statut inconnu est ignoré : le filtre affiché reste cohérent avec la liste.
    let statuses = filters.statuses();
    let role_filter = role_filter_options().await?;
    // Un id inconnu est ignoré : les cases cochées restent celles de la liste affichée.
    let selected: Vec<u64> = requested_roles
        .into_iter()
        .filter(|id| role_filter.iter().any(|option| option.value == id.to_string()))
        .collect();
    let users = list_users::handle(filters.search.as_deref(), &selected, &statuses).await?;
    let stats = user_stats::handle().await?;

    Ok(contracts::render(UsersIndexProps {
        users: user_transformer::to_page(&users),
        search: filters.search,
        selected_roles: selected.iter().map(u64::to_string).collect(),
        selected_statuses: statuses.iter().map(|status| status.code().to_owned()).collect(),
        role_options: role_filter,
        status_options: status_filter_options().await?,
        team_options: team_filter_options(),
        tab_counts: user_stats::tab_counts(&stats),
        stats,
        me: me.id,
        roles: role_options().await?,
        ttl_days: INVITATION_TTL_DAYS,
        phone_prefix: mockup::PHONE_PREFIX.to_owned(),
        suspension: user_file::suspension_options().await?,
        departure_reasons: ReferenceValue::active_in(ReferenceList::DepartureReasons)
            .await?
            .iter()
            .map(reference_option)
            .collect(),
        import_template: import_template().await?,
    }))
}

/// Le modèle de S26 : les colonnes reconnues et une ligne d'exemple tirée des référentiels,
/// pour qu'elle passe telle quelle la vérification.
async fn import_template() -> laravel::Result<String> {
    let first = |values: Vec<ReferenceValue>| {
        values
            .into_iter()
            .next()
            .map(|value| value.label_fr)
            .unwrap_or_default()
    };
    let job_title = first(ReferenceValue::active_in(ReferenceList::JobTitles).await?);
    let site = first(ReferenceValue::active_in(ReferenceList::Sites).await?);
    let role = Role::query()
        .filter(Role::is_super.eq(false))
        .order_by(Role::label.asc())
        .first()
        .await?
        .map(|role| role.label)
        .unwrap_or_default();
    let team = mockup::TEAM_LIST[0].0;
    let cell = |text: &str| {
        if text.contains([',', '"', '\n']) {
            format!("\"{}\"", text.replace('"', "\"\""))
        } else {
            text.to_owned()
        }
    };
    Ok(format!(
        "prenom,nom,email,poste,site,equipe,role,telephone\nAwa,Mensah,awa.mensah@exemple.com,{},{},{},{},{}\n",
        cell(&job_title),
        cell(&site),
        cell(team),
        cell(&role),
        mockup::PHONE_PREFIX.to_owned() + "0700000000",
    ))
}

fn option(value: impl Into<String>, label: impl Into<String>) -> FilterOption {
    FilterOption {
        value: value.into(),
        label: label.into(),
    }
}

/// Les cases du « Filtre Rôles » avec leur nombre de comptes, dans l'ordre de la maquette : le
/// rôle super d'abord, les rôles métier par libellé, le rôle système attribué à tous à la fin.
async fn role_filter_options() -> laravel::Result<Vec<CountedOption>> {
    let mut roles = Role::query().with_count(Role::users).get().await?;
    roles.sort_by(|a, b| {
        b.is_super
            .cmp(&a.is_super)
            .then_with(|| a.is_system.cmp(&b.is_system))
            .then_with(|| a.label.cmp(&b.label))
    });
    Ok(roles
        .iter()
        .map(|role| CountedOption {
            value: role.id.to_string(),
            label: role.label.clone(),
            count: role.users.count(),
        })
        .collect())
}

/// Les statuts de 05 §7 (clés `users.status.<code>`) et leur nombre de comptes.
async fn status_filter_options() -> laravel::Result<Vec<CountedOption>> {
    let mut options = Vec::new();
    for status in UserStatus::ALL {
        options.push(CountedOption {
            value: status.code().to_owned(),
            label: status.label_key().to_owned(),
            count: User::query().filter(User::status.eq(status)).count().await?,
        });
    }
    Ok(options)
}

/// Les équipes de la maquette jusqu'à U4 (D-116) : affichées, leur choix annonce « Bientôt ».
fn team_filter_options() -> Vec<CountedOption> {
    mockup::TEAM_LIST
        .iter()
        .map(|(name, count)| CountedOption {
            value: (*name).to_owned(),
            label: (*name).to_owned(),
            count: *count,
        })
        .collect()
}

/// `POST /admin/users` : S25, inviter par e-mail ou créer les comptes tout de suite (D-113).
/// Les mots de passe temporaires partent dans le flash `passwords`, lu une fois par E24.
pub async fn store(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<InviteUsers>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let origin = Origin::from_request(&request, Some(me.id));
    let roles = Role::query().filter(Role::id.is_in(&input.role_ids)).get().await?;
    let mut role_labels: Vec<String> = input
        .role_ids
        .iter()
        .filter_map(|id| roles.iter().find(|role| role.id == *id).map(|role| role.label.clone()))
        .collect();
    role_labels.dedup();

    Ok(match invite_users::handle(&me, input, &origin).await? {
        Outcome::Invited(count) => {
            Redirect::back().with("status", message("users.invite.sent", &[("count", count.to_string())]))
        }
        Outcome::Created(items) => Redirect::back()
            .with(
                "status",
                message("users.invite.created", &[("count", items.len().to_string())]),
            )
            .with(
                "passwords",
                IssuedPasswords {
                    context: "created".to_owned(),
                    items,
                    roles: role_labels,
                    signed_out: None,
                },
            ),
    })
}

/// `GET /admin/users/{user}` : S21 · Profil.
pub async fn show(Authenticated(me): Authenticated<User>, user: User, session: Session) -> laravel::Result<Page> {
    me.authorize(UserPolicy::view, &user).await?;
    let file = user_file::build(&me, &user, Tab::Profile, Some(&session.id())).await?;
    Ok(contracts::render(profile_props(&user, file).await?))
}

/// L'onglet Profil d'une fiche, vue d'administration ou Mon profil (S60).
pub async fn profile_props(user: &User, file: UserFile) -> laravel::Result<UsersShowProps> {
    let profile = UserProfile::of(user.id).await?;
    let job_title_id = profile.as_ref().and_then(|profile| profile.job_title_id);
    let site_id = profile.as_ref().and_then(|profile| profile.site_id);
    let invitation = Invitation::query()
        .filter(Invitation::user_id.eq(user.id))
        .order_by(Invitation::created_at.asc())
        .first()
        .await?;
    let created_by = match invitation.as_ref().and_then(|invitation| invitation.invited_by) {
        Some(id) => User::find(id).await?.map(|author| author.name),
        None => None,
    };
    let login_method = if file.mfa_enabled {
        "users.account.method_password_mfa"
    } else {
        "users.account.method_password"
    };

    Ok(UsersShowProps {
        file,
        profile: ProfileValues {
            first_name: user.first_name.clone(),
            last_name: user.last_name.clone(),
            email: user.email.clone(),
            phone: user.phone.clone(),
            locale: user.locale.clone(),
            timezone: user.timezone.clone(),
            job_title_id,
            site_id,
            manager_id: profile.as_ref().and_then(|profile| profile.manager_id),
        },
        options: ProfileOptions {
            job_titles: references(ReferenceList::JobTitles, job_title_id).await?,
            sites: references(ReferenceList::Sites, site_id).await?,
            managers: managers(user).await?,
            locales: vec![option("fr", "core.locale.fr"), option("en", "core.locale.en")],
            timezones: timezones(),
        },
        account: AccountFacts {
            internal_id: format!("USR-{:04}", user.id),
            created_at: user.created_at,
            created_by,
            invited: invitation.is_some(),
            invitation_accepted_at: invitation.and_then(|invitation| invitation.accepted_at),
            login_method: login_method.to_owned(),
        },
        custom_fields: CustomFields {
            employee_number: format!("MZ-{:04}", user.id),
            hired_on: user.created_at,
            emergency_contact: mockup::emergency_contact(&user.email).map(str::to_owned),
        },
    })
}

/// Les valeurs actives d'une liste, plus la valeur déjà choisie si elle a été désactivée
/// depuis : elle reste affichée sur la fiche (RG-12).
async fn references(list: ReferenceList, current: Option<u64>) -> laravel::Result<Vec<ReferenceOption>> {
    let mut values = ReferenceValue::active_in(list).await?;
    if let Some(id) = current
        && !values.iter().any(|value| value.id == id)
        && let Some(value) = ReferenceValue::find_in(list, id).await?
    {
        values.push(value);
    }
    Ok(values.iter().map(reference_option).collect())
}

/// Responsable hiérarchique : les autres comptes actifs, par nom (RG-25).
async fn managers(user: &User) -> laravel::Result<Vec<FilterOption>> {
    let others = User::query()
        .filter(User::id.ne(user.id) & User::status.eq(UserStatus::Active))
        .order_by(User::name.asc())
        .get()
        .await?;
    Ok(others
        .iter()
        .map(|other| option(other.id.to_string(), other.name.clone()))
        .collect())
}

/// Les fuseaux IANA de la base embarquée, « Zone/Ville (GMT+1) », par nom.
fn timezones() -> Vec<FilterOption> {
    let now = laravel::now().timestamp();
    let mut names: Vec<String> = laravel::time::tz::db()
        .available()
        .map(|name| name.as_str().to_owned())
        .filter(|name| {
            name.contains('/') && !name.starts_with("Etc/") && !name.starts_with("SystemV/") && !name.starts_with("US/")
        })
        .collect();
    names.sort();
    names.dedup();
    names
        .into_iter()
        .filter_map(|name| {
            let zone = laravel::time::tz::db().get(&name).ok()?;
            let seconds = zone.to_offset(now).seconds();
            let (sign, seconds) = if seconds < 0 { ('-', -seconds) } else { ('+', seconds) };
            let (hours, minutes) = (seconds / 3600, seconds % 3600 / 60);
            let offset = if minutes == 0 {
                format!("GMT{sign}{hours}")
            } else {
                format!("GMT{sign}{hours}:{minutes:02}")
            };
            Some(option(name.clone(), format!("{name} ({offset})")))
        })
        .collect()
}

/// `PUT /admin/users/{user}` : M28, retour sur l'onglet Profil.
pub async fn update(
    Authenticated(me): Authenticated<User>,
    mut user: User,
    form: ValidRequest<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    update_profile::handle(&mut user, input, &Origin::from_request(&request, Some(me.id))).await?;

    Ok(Redirect::back().with("status", message("users.profile.saved", &[("name", &user.name)])))
}

pub async fn role_options() -> laravel::Result<Vec<RoleOption>> {
    let roles = Role::query().order_by(Role::label.asc()).get().await?;
    Ok(roles.iter().map(role_transformer::to_option).collect())
}
