use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::{Role, RoleAssignment, RoleCapability};

/// Statut d'un compte (D-085). Seules les transitions de 05 §7 sont permises ; seul `Active` se connecte (RG-03).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Type, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserStatus {
    Invited,
    Active,
    Suspended,
    Deactivated,
}

impl UserStatus {
    pub const ALL: [UserStatus; 4] = [Self::Active, Self::Invited, Self::Suspended, Self::Deactivated];

    /// Le code stocké (`active`…), aussi employé dans les filtres et les clés `users.status.<code>`.
    pub fn code(self) -> &'static str {
        match self {
            Self::Invited => "invited",
            Self::Active => "active",
            Self::Suspended => "suspended",
            Self::Deactivated => "deactivated",
        }
    }

    /// La clé du libellé (écrite en entier pour que `scripts/i18n.ts` la trouve).
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Invited => "users.status.invited",
            Self::Active => "users.status.active",
            Self::Suspended => "users.status.suspended",
            Self::Deactivated => "users.status.deactivated",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.code() == code)
    }
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    /// Nom complet, tenu à jour depuis `first_name` et `last_name` (D-110) : listes, recherche, tri.
    pub name: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    /// Null pour un invité qui n'a pas encore accepté (S05).
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub status: UserStatus,
    /// Mot de passe temporaire : toute page renvoie vers S07 tant qu'il n'est pas changé (D-114).
    #[default]
    pub must_change_password: bool,
    /// Null : la valeur de l'organisation.
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub theme: Option<String>,
    /// E.164 (RG-26).
    pub phone: Option<String>,
    /// Photo de profil sur le disque `public` (`avatars/….jpg`) ; null : les initiales.
    pub avatar_path: Option<String>,
    pub last_login_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role, RoleAssignment>,
}

impl User {
    /// Le nom complet affiché partout : « Prénom Nom ».
    pub fn full_name(first_name: &str, last_name: &str) -> String {
        format!("{} {}", first_name.trim(), last_name.trim()).trim().to_owned()
    }
}

/// Destinataire des e-mails (invitation, réinitialisation, avis de suspension).
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        let first_name = fake.first_name();
        let last_name = fake.last_name();
        create!(User {
            name: User::full_name(&first_name, &last_name),
            first_name,
            last_name,
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    /// Prénom et nom ; le nom complet en découle.
    pub fn named(self, first_name: &'static str, last_name: &'static str) -> Self {
        self.state(move |user, _| {
            user.name(User::full_name(first_name, last_name))
                .first_name(first_name)
                .last_name(last_name)
        })
    }

    pub fn status(self, status: UserStatus) -> Self {
        self.state(move |user, _| user.status(status))
    }

    /// Mot de passe temporaire à changer (D-114).
    pub fn must_change_password(self) -> Self {
        self.state(|user, _| user.must_change_password(true))
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    /// Rôle `super-admin` : toutes les capabilities.
    pub fn super_admin(self) -> Self {
        self.after_creating(|user| async move {
            let role = Role::named(Role::SUPER_ADMIN, "Super administrateur", true).await?;
            user.roles().attach(&role).await?;
            Ok(())
        })
    }

    /// Un rôle `name` (créé au besoin) qui accorde exactement `capabilities`.
    pub fn with_role(self, name: &'static str, capabilities: &'static [&'static str]) -> Self {
        self.after_creating(move |user| async move {
            let role = Role::named(name, name, false).await?;
            RoleCapability::grant(&role, capabilities).await?;
            user.roles().attach(&role).await?;
            Ok(())
        })
    }
}
