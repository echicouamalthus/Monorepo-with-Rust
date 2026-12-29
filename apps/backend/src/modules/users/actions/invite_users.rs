use std::collections::HashSet;

use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::{create, update};
use laravel::validation::invalid;
use serde_json::json;

use crate::modules::auth::access::temporary_password;
use crate::modules::auth::contracts::IssuedPassword;
use crate::modules::auth::{Role, User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::core::i18n::message;
use crate::modules::teams::actions::{add_members, may_assign_roles};
use crate::modules::teams::models::Team;
use crate::modules::users::invitations;
use crate::modules::users::models::{Invitation, InvitationStatus};
use crate::modules::users::validators::InviteUsers;

/// Ce que S25 a fait : des invitations envoyées, ou des comptes créés avec leur mot de passe
/// temporaire, à montrer une seule fois (E24).
pub enum Outcome {
    Invited(usize),
    Created(Vec<IssuedPassword>),
}

/// Prénom et nom devinés de l'adresse (`aicha.traore@…` → Aicha, Traore) : l'invité les corrige
/// en S05, le compte créé en S07 (D-113).
pub fn names_from_email(email: &str) -> (String, String) {
    let local = email.split('@').next().unwrap_or(email);
    let mut words = local
        .split(['.', '_', '-'])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut letters = word.chars();
            letters
                .next()
                .map(|first| first.to_uppercase().chain(letters).collect::<String>())
                .unwrap_or_default()
        });
    let first = words.next().unwrap_or_default();
    let last = words.collect::<Vec<_>>().join(" ");
    (first, last)
}

/// S25 (FR-051, D-113). Une adresse déjà prise par un compte qui n'est plus `invited` est
/// refusée ; un compte `invited` sans invitation en attente en reçoit une nouvelle (05 §7).
pub async fn handle(actor: &User, input: InviteUsers, origin: &Origin) -> laravel::Result<Outcome> {
    let create_now = input.mode == "create";
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for (index, entry) in input.entries.iter().enumerate() {
        let email = entry.email.trim().to_lowercase();
        if !seen.insert(email.clone()) {
            invalid!(format!("entries.{index}.email") => message("users.invite.duplicate", &[("email", &email)]));
        }
        let existing = User::first_where(User::email.eq(&email)).await?;
        if let Some(user) = &existing {
            if user.status != UserStatus::Invited {
                invalid!(format!("entries.{index}.email") => message("users.invite.email_taken", &[("email", &email)]));
            }
            if Invitation::pending_for(user.id)
                .await?
                .is_some_and(|invitation| invitation.is_open())
            {
                invalid!(format!("entries.{index}.email") => message("users.invite.pending", &[("email", &email)]));
            }
        }
        let phone = entry
            .phone
            .as_deref()
            .map(|phone| phone.split_whitespace().collect::<String>())
            .filter(|phone| !phone.is_empty());
        if let Some(phone) = &phone
            && User::query()
                .filter(User::phone.eq(phone) & User::email.ne(&email))
                .exists()
                .await?
        {
            invalid!(format!("entries.{index}.phone") => "users.profile.phone_taken");
        }
        entries.push((email, phone, existing));
    }
    let team = match input.team_id {
        Some(id) => Some(Team::find_or_fail(id).await?),
        None => None,
    };
    // D-123, vérifié avant de créer le moindre compte.
    if team.as_ref().is_some_and(|team| team.default_role_id.is_some()) && !may_assign_roles(origin).await? {
        invalid!(team_id => "teams.team.assign_required");
    }
    let roles = Role::query().filter(Role::id.is_in(&input.role_ids)).get().await?;
    let role_labels: Vec<&str> = roles.iter().map(|role| role.label.as_str()).collect();

    let (outcome, user_ids) = db::transaction(async |_| {
        let mut issued = Vec::new();
        let mut user_ids = Vec::new();
        for (email, phone, existing) in &entries {
            let mut user = match existing {
                Some(user) => user.clone(),
                None => {
                    let (first_name, last_name) = names_from_email(email);
                    create!(User {
                        name: User::full_name(&first_name, &last_name),
                        first_name,
                        last_name,
                        email,
                        password: None::<PasswordHash>,
                        status: UserStatus::Invited,
                    })
                    .await?
                }
            };
            if phone.is_some() {
                update!(user {
                    phone: phone.as_deref()
                })
                .await?;
            }
            user.roles().sync(&input.role_ids).await?;
            user_ids.push(user.id);

            if create_now {
                // Une invitation échue de ce compte ne servira plus.
                Invitation::query()
                    .filter(Invitation::user_id.eq(user.id) & Invitation::status.eq(InvitationStatus::Pending))
                    .update()
                    .status(InvitationStatus::Revoked)
                    .revoked_at(laravel::now())
                    .await?;
                let password = temporary_password();
                update!(user {
                    password: &password,
                    status: UserStatus::Active,
                    must_change_password: true,
                    email_verified_at: laravel::now(),
                })
                .await?;
                origin
                    .entry("user.created")
                    .target("user", user.id)
                    .after(json!({ "email": user.email, "roles": role_labels }))
                    .record()
                    .await?;
                issued.push(IssuedPassword {
                    name: user.name.clone(),
                    email: user.email.clone(),
                    password,
                });
            } else {
                invitations::issue(&user, actor).await?;
                origin
                    .entry("user.invited")
                    .target("user", user.id)
                    .after(json!({ "email": user.email, "roles": role_labels }))
                    .record()
                    .await?;
            }
        }
        let outcome = if create_now {
            Outcome::Created(issued)
        } else {
            Outcome::Invited(entries.len())
        };
        Ok((outcome, user_ids))
    })
    .await?;
    if let Some(team) = &team {
        add_members::handle(team, &user_ids, origin).await?;
    }
    Ok(outcome)
}
