//! L'en-tête commun des onglets de la fiche (S21 à S24) : identité, bandeau E21, onglets,
//! carte latérale et choix de M21.

use crate::modules::auth::authz::user_can;
use crate::modules::auth::{Role, User, UserStatus, two_factor};
use crate::modules::core::i18n::message;
use crate::modules::settings::{ReferenceList, ReferenceValue};
use crate::modules::teams::queries::memberships;
use crate::modules::users::actions::update_avatar;
use crate::modules::users::contracts::{
    FileAbilities, FileTab, FileTeam, FilterOption, ReferenceOption, RoleBadge, StatusBanner, SuspensionOptions,
    UserFile,
};
use crate::modules::users::mockup;
use crate::modules::users::models::{Deactivation, Suspension};
use crate::modules::users::policies::UserPolicy;
use crate::modules::users::queries::devices;

/// L'adresse de Mon profil (S60).
pub const ACCOUNT_URL: &str = "/account";

/// Les onglets de la fiche, dans l'ordre de la maquette. Équipes montre la maquette jusqu'à U4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Profile,
    Roles,
    Teams,
    Sessions,
    Activity,
}

pub fn reference_option(value: &ReferenceValue) -> ReferenceOption {
    ReferenceOption {
        value: value.id.to_string(),
        label_fr: value.label_fr.clone(),
        label_en: value.label_en.clone(),
    }
}

/// La fiche d'un compte vue depuis l'administration (`/admin/users/{id}`).
pub async fn build(me: &User, user: &User, active: Tab, current_session: Option<&str>) -> laravel::Result<UserFile> {
    assemble(me, user, active, current_session, false).await
}

/// Mon profil (S60, D-087) : la même fiche appliquée à soi-même sous `/account`. Seuls
/// prénom, nom, téléphone, langue, fuseau et photo y changent ; ni rôle ni suspension.
pub async fn build_own(me: &User, active: Tab, current_session: Option<&str>) -> laravel::Result<UserFile> {
    assemble(me, me, active, current_session, true).await
}

async fn assemble(
    me: &User,
    user: &User,
    active: Tab,
    current_session: Option<&str>,
    account: bool,
) -> laravel::Result<UserFile> {
    let is_me = me.id == user.id;
    let roles = assigned_roles(user).await?;
    let can = if account {
        FileAbilities {
            update: true,
            suspend: false,
            assign_roles: false,
            reset_password: false,
            reset_two_factor: false,
        }
    } else {
        FileAbilities {
            update: UserPolicy::update(me, user).await?.allowed(),
            suspend: !is_me && UserPolicy::suspend(me, user).await?.allowed(),
            assign_roles: UserPolicy::assign_roles(me, user).await?.allowed(),
            reset_password: !is_me
                && user.status == UserStatus::Active
                && UserPolicy::reset_password(me, user).await?.allowed(),
            reset_two_factor: UserPolicy::reset_two_factor(me, user).await?.allowed(),
        }
    };
    let base_url = if account {
        ACCOUNT_URL.to_owned()
    } else {
        format!("/admin/users/{}", user.id)
    };
    let suspension = if can.suspend && user.status == UserStatus::Active {
        Some(suspension_options().await?)
    } else {
        None
    };

    Ok(UserFile {
        id: user.id,
        name: user.name.clone(),
        first_name: user.first_name.clone(),
        email: user.email.clone(),
        avatar_url: update_avatar::url(user.avatar_path.as_deref()),
        status: user.status,
        roles: roles
            .iter()
            .map(|role| RoleBadge {
                id: role.id,
                label: role.label.clone(),
                is_super: role.is_super,
                is_system: role.is_system,
            })
            .collect(),
        member_since: user.created_at,
        last_login_at: user.last_login_at,
        banner: banner(user).await?,
        sessions: devices::of(user, current_session).await?,
        tabs: tabs(me, &base_url, active, account).await?,
        base_url,
        account,
        can,
        suspension,
        is_me,
        team: memberships::of(user.id)
            .await?
            .into_iter()
            .next()
            .map(|membership| FileTeam {
                name: membership.team.name,
                lead: membership.member.is_lead,
                inherited_role: membership.default_role,
            }),
        mfa_enabled: two_factor::is_enabled(user).await?,
        two_factor_required_by: two_factor::required_by(user).await?,
        password_age_days: user.password.is_some().then_some(mockup::PASSWORD_AGE_DAYS),
    })
}

/// Les rôles d'un compte dans l'ordre où ils lui ont été attribués (S21, S28).
pub async fn assigned_roles(user: &User) -> laravel::Result<Vec<Role>> {
    let mut roles = user
        .roles()
        .joined()
        .query(|roles| roles.order_by(Role::label.asc()))
        .get()
        .await?;
    roles.sort_by_key(|role| role.join.created_at);
    Ok(roles.into_iter().map(|role| role.model).collect())
}

async fn tabs(me: &User, base: &str, active: Tab, account: bool) -> laravel::Result<Vec<FileTab>> {
    let roles_label = if account {
        "users.file.tab_my_permissions"
    } else {
        "users.file.tab_roles"
    };
    let mut tabs = vec![
        (Tab::Profile, "users.file.tab_profile", base.to_owned()),
        (Tab::Roles, roles_label, format!("{base}/roles")),
        (Tab::Teams, "users.file.tab_teams", format!("{base}/teams")),
        (Tab::Sessions, "users.file.tab_sessions", format!("{base}/sessions")),
    ];
    // Activité demande `audit.view` (03 §3.3), sauf pour sa propre activité (S60).
    if account || user_can(me, "audit.view").await? {
        tabs.push((Tab::Activity, "users.file.tab_activity", format!("{base}/activity")));
    }
    Ok(tabs
        .into_iter()
        .map(|(tab, label, href)| FileTab {
            label: label.to_owned(),
            href,
            active: tab == active,
        })
        .collect())
}

async fn author_name(id: Option<u64>) -> laravel::Result<Option<String>> {
    Ok(match id {
        Some(id) => User::find(id).await?.map(|user| user.name),
        None => None,
    })
}

/// Bandeau E21 : motif, date, auteur, fin prévue.
async fn banner(user: &User) -> laravel::Result<Option<StatusBanner>> {
    let (since, by, reason_id, ends_at, comment) = match user.status {
        UserStatus::Suspended => match Suspension::current(user.id).await? {
            Some(s) => (s.starts_at, s.suspended_by, s.reason_id, s.ends_at, s.comment),
            None => return Ok(None),
        },
        UserStatus::Deactivated => match Deactivation::current(user.id).await? {
            Some(d) => (d.deactivated_at, d.deactivated_by, d.reason_id, None, d.comment),
            None => return Ok(None),
        },
        UserStatus::Active | UserStatus::Invited => return Ok(None),
    };
    let Some(reason) = ReferenceValue::find(reason_id).await? else {
        return Ok(None);
    };
    Ok(Some(StatusBanner {
        status: user.status,
        since,
        by: author_name(by).await?,
        reason: reference_option(&reason),
        ends_at,
        comment,
    }))
}

/// Motifs de suspension et délais de réactivation (M21).
pub async fn suspension_options() -> laravel::Result<SuspensionOptions> {
    let reasons = ReferenceValue::active_in(ReferenceList::SuspensionReasons).await?;
    let mut reactivations = vec![FilterOption {
        value: "manual".to_owned(),
        label: "users.suspend.manual".to_owned(),
    }];
    reactivations.extend([7, 30, 90].map(|days| FilterOption {
        value: format!("days_{days}"),
        label: message("users.suspend.after_days", &[("days", days.to_string())]),
    }));
    Ok(SuspensionOptions {
        reasons: reasons.iter().map(reference_option).collect(),
        reactivations,
    })
}
