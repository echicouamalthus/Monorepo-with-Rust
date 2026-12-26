use std::collections::HashMap;

use laravel::db::seeder;
use laravel::hash::PasswordHash;
use laravel::model::{create, joined, model, row, update};
use laravel::time::{Dates, Timestamp, ToSpan};
use serde_json::json;

use crate::modules::auth::{ApiToken, Role, RoleAssignment, RoleCapability, User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::settings::{ReferenceList, ReferenceValue};
use crate::modules::users::models::{Deactivation, Invitation, InvitationStatus, Suspension, UserProfile};

/// Une personne de la maquette : prénom, nom, email, rôles, statut, dernière connexion,
/// poste, site, téléphone.
struct Person<'a> {
    first_name: &'a str,
    last_name: &'a str,
    email: &'a str,
    roles: Vec<&'a Role>,
    status: UserStatus,
    last_login_at: Option<Timestamp>,
    job_title: &'a str,
    site: &'a str,
    phone: Option<&'a str>,
}

/// Accorde des droits avec leur portée ; une portée déjà en base est remplacée.
async fn grant(role: &Role, capabilities: &[(&str, &str)]) -> laravel::Result<()> {
    let rows: Vec<_> = capabilities
        .iter()
        .map(|(capability, scope)| {
            row!(RoleCapability {
                role_id: role.id,
                capability: *capability,
                scope: *scope
            })
        })
        .collect();
    RoleCapability::upsert(
        rows,
        (RoleCapability::role_id, RoleCapability::capability),
        [RoleCapability::scope],
    )
    .await?;
    Ok(())
}

async fn reference(list: ReferenceList, code: &str) -> laravel::Result<Option<u64>> {
    Ok(ReferenceValue::query()
        .filter(ReferenceValue::list_code.eq(list.code()) & ReferenceValue::code.eq(code))
        .first()
        .await?
        .map(|value| value.id))
}

/// Rôles et comptes de la maquette (S20, S21 de `Maquette.pen`, 05 §8) : statuts variés,
/// profils, responsables, une suspension et une désactivation avec leur motif.
/// Mot de passe : `password`. Après `references_demo`. Peut être relancé.
#[seeder]
pub async fn users_demo() -> laravel::Result<()> {
    let mut admin = Role::named(Role::SUPER_ADMIN, "Super administrateur", true).await?;
    if admin.description.is_none() {
        update!(admin {
            description: Some("Accès complet à tous les modules. Non modifiable.")
        })
        .await?;
    }
    let mut viewer = Role::named("viewer", "Lecteur", false).await?;
    // Attribué à tous dans la maquette : rôle système, avec son cadenas (D-089), et les droits
    // `*.view` en portée « Tout » (05 §4).
    if !viewer.is_system {
        update!(viewer { is_system: true }).await?;
    }
    if viewer.description.is_none() {
        update!(viewer {
            description: Some("Consultation seule de tous les modules actifs.")
        })
        .await?;
    }
    grant(
        &viewer,
        &[("users.view", "all"), ("audit.view", "all"), ("rbac.view", "all")],
    )
    .await?;
    let mut roles = HashMap::new();
    // Quelques droits réels du catalogue et leur portée, pour que S28, S40 à S42 et M24 comptent
    // des permissions ; aucun n'ouvre la zone d'administration (pas de `admin.access`).
    for (name, label, description, capabilities) in [
        (
            "manager-ops",
            "Manager",
            "Valide les factures et les paiements de son équipe.",
            &[("users.view", "team"), ("audit.view", "all")][..],
        ),
        (
            "accountant",
            "Comptable",
            "Factures, paiements et rapports financiers.",
            &[("users.view", "own")][..],
        ),
        (
            "developer",
            "Développeur",
            "Paramètres techniques, intégrations et journaux.",
            &[("audit.view", "all"), ("blog.write", "own")][..],
        ),
        (
            "sales",
            "Commercial",
            "Clients, devis et commandes de son portefeuille.",
            &[("blog.write", "all"), ("blog.publish", "all")][..],
        ),
        (
            "support",
            "Support",
            "Fiches clients et tickets, sans données financières.",
            &[("users.view", "team"), ("users.reset_password", "team")][..],
        ),
        (
            "hr",
            "RH",
            "Employés, contrats et congés.",
            &[
                ("users.view", "all"),
                ("users.invite", "all"),
                ("users.update", "all"),
                ("users.import", "all"),
            ][..],
        ),
        (
            "warehouse",
            "Magasinier",
            "Articles, entrepôts et mouvements de stock.",
            &[("blog.taxonomy", "all")][..],
        ),
    ] {
        let mut role = Role::named(name, label, false).await?;
        if role.description.is_none() {
            update!(role {
                description: Some(description)
            })
            .await?;
        }
        grant(&role, capabilities).await?;
        roles.insert(name, role);
    }

    let now = laravel::now();
    let people = [
        Person {
            first_name: "Awa",
            last_name: "Mensah",
            email: "awa.mensah@mzgroupe.ci",
            roles: vec![&admin],
            status: UserStatus::Active,
            last_login_at: Some(now.minus(5.minutes()).timestamp()),
            job_title: "DG",
            site: "ABJ_PLATEAU",
            phone: Some("+2250701020304"),
        },
        Person {
            first_name: "Kofi",
            last_name: "Diallo",
            email: "kofi.diallo@mzgroupe.ci",
            roles: vec![&roles["manager-ops"], &roles["accountant"]],
            status: UserStatus::Active,
            last_login_at: Some(now.minus(3.hours()).timestamp()),
            job_title: "CHEF_COMPTA",
            site: "ABJ_PLATEAU",
            phone: Some("+2250708091011"),
        },
        Person {
            first_name: "Ibrahim",
            last_name: "Sow",
            email: "ibrahim.sow@mzgroupe.ci",
            roles: vec![&roles["developer"]],
            status: UserStatus::Active,
            last_login_at: Some(now.minus(1.day()).timestamp()),
            job_title: "DEV",
            site: "ABJ_ZONE4",
            phone: None,
        },
        Person {
            first_name: "Fatou",
            last_name: "Ndiaye",
            email: "fatou.ndiaye@mzgroupe.ci",
            roles: vec![&roles["accountant"]],
            status: UserStatus::Invited,
            last_login_at: None,
            job_title: "COMPTABLE",
            site: "ABJ_PLATEAU",
            phone: None,
        },
        Person {
            first_name: "Moussa",
            last_name: "Koné",
            email: "moussa.kone@mzgroupe.ci",
            roles: vec![&roles["warehouse"]],
            status: UserStatus::Invited,
            last_login_at: None,
            job_title: "MAGASINIER",
            site: "BOUAKE",
            phone: None,
        },
        Person {
            first_name: "Yao",
            last_name: "Kouassi",
            email: "yao.kouassi@mzgroupe.ci",
            roles: vec![&roles["sales"]],
            status: UserStatus::Suspended,
            last_login_at: Some(now.minus(13.days()).timestamp()),
            job_title: "COMMERCIAL",
            site: "SAN_PEDRO",
            phone: None,
        },
        Person {
            first_name: "Mariam",
            last_name: "Traoré",
            email: "mariam.traore@mzgroupe.ci",
            roles: vec![&roles["support"], &viewer],
            status: UserStatus::Active,
            last_login_at: Some(now.minus(9.days()).timestamp()),
            job_title: "SUPPORT",
            site: "ABJ_ZONE4",
            phone: None,
        },
        Person {
            first_name: "Jean",
            last_name: "Koffi",
            email: "jean.koffi@mzgroupe.ci",
            roles: vec![&viewer],
            status: UserStatus::Deactivated,
            last_login_at: Some(now.minus(53.days()).timestamp()),
            job_title: "MAGASINIER",
            site: "BOUAKE",
            phone: None,
        },
    ];

    let mut created: HashMap<&str, User> = HashMap::new();
    for person in &people {
        if User::first_where(User::email.eq(person.email)).await?.is_some() {
            continue;
        }
        let name = User::full_name(person.first_name, person.last_name);
        let (first_name, last_name, email, status) = (person.first_name, person.last_name, person.email, person.status);
        let mut user = create!(User::factory() { name, first_name, last_name, email, status }).await?;
        update!(user {
            last_login_at: person.last_login_at,
            phone: person.phone,
        })
        .await?;
        if person.email == KOFI {
            update!(user {
                created_at: now.minus(297.days()).timestamp(),
                locale: Some("fr"),
                timezone: Some("Africa/Abidjan"),
            })
            .await?;
        }
        created.insert(person.email, user);
    }
    let Some(awa) = User::first_where(User::email.eq("awa.mensah@mzgroupe.ci")).await? else {
        return Ok(());
    };
    let by_awa = Origin {
        actor_id: Some(awa.id),
        ..Origin::system()
    };

    for person in &people {
        let Some(user) = created.get(person.email) else {
            continue;
        };
        for role in &person.roles {
            // S28 : le rôle Comptable de Kofi vient plus tard, avec son équipe (maquette).
            let assigned_at = if person.email == KOFI && role.name == "accountant" {
                user.created_at
                    .saturating_add((101 * 24).hours())
                    .unwrap_or(user.created_at)
            } else {
                user.created_at
            };
            user.roles()
                .attach((
                    *role,
                    joined!(RoleAssignment {
                        assigned_by: Some(awa.id),
                        created_at: Some(assigned_at),
                    }),
                ))
                .await?;
        }
        let manager = match person.email {
            "awa.mensah@mzgroupe.ci" => None,
            "fatou.ndiaye@mzgroupe.ci" => created.get("kofi.diallo@mzgroupe.ci").map(|kofi| kofi.id),
            _ => Some(awa.id),
        };
        create!(UserProfile {
            user_id: user.id,
            job_title_id: reference(ReferenceList::JobTitles, person.job_title).await?,
            site_id: reference(ReferenceList::Sites, person.site).await?,
            manager_id: manager,
        })
        .await?;

        match person.status {
            UserStatus::Suspended => {
                let Some(reason_id) = reference(ReferenceList::SuspensionReasons, "LONG_ABSENCE").await? else {
                    continue;
                };
                create!(Suspension {
                    user_id: user.id,
                    reason_id,
                    comment: Some("Congé longue durée, retour prévu début mars."),
                    starts_at: now.minus(12.days()).timestamp(),
                    ends_at: Some(now.plus(60.days()).timestamp()),
                    suspended_by: Some(awa.id),
                    lifted_at: None::<Timestamp>,
                    lifted_by: None::<u64>,
                })
                .await?;
                by_awa
                    .entry("user.suspended")
                    .target("user", user.id)
                    .after(json!({ "reason": "LONG_ABSENCE" }))
                    .record()
                    .await?;
            }
            UserStatus::Deactivated => {
                let Some(reason_id) = reference(ReferenceList::DepartureReasons, "VOLUNTARY").await? else {
                    continue;
                };
                create!(Deactivation {
                    user_id: user.id,
                    reason_id,
                    comment: None::<String>,
                    deactivated_at: now.minus(50.days()).timestamp(),
                    deactivated_by: Some(awa.id),
                    reactivated_at: None::<Timestamp>,
                    reactivated_by: None::<u64>,
                })
                .await?;
                by_awa
                    .entry("user.deactivated")
                    .target("user", user.id)
                    .after(json!({ "reason": "VOLUNTARY" }))
                    .record()
                    .await?;
            }
            UserStatus::Invited => {
                // Fatou attend encore (5 jours restants) ; le lien de Moussa a expiré hier (S27).
                // Jetons inconnus : la démo ne sert pas de vrai lien, « Renvoyer » en crée un.
                let (sent, expires_at, status) = if person.email == "moussa.kone@mzgroupe.ci" {
                    (now.minus(8.days()), now.minus(1.day()), InvitationStatus::Expired)
                } else {
                    (now.minus(2.days()), now.plus(5.days()), InvitationStatus::Pending)
                };
                let (_, token_hash) = Invitation::new_token();
                create!(Invitation {
                    user_id: user.id,
                    email: &user.email,
                    token_hash,
                    status,
                    invited_by: Some(awa.id),
                    expires_at: expires_at.timestamp(),
                    accepted_at: None::<Timestamp>,
                    revoked_at: None::<Timestamp>,
                    created_at: sent.timestamp(),
                    updated_at: sent.timestamp(),
                })
                .await?;
                let mut user = user.clone();
                update!(user {
                    password: None::<PasswordHash>
                })
                .await?;
                by_awa.entry("user.invited").target("user", user.id).record().await?;
            }
            UserStatus::Active if person.email == KOFI => kofi_demo(user, &awa).await?,
            UserStatus::Active => {}
        }
    }

    Ok(())
}

const KOFI: &str = "kofi.diallo@mzgroupe.ci";
const CHROME_WINDOWS: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";
const FIREFOX_LINUX: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0";

/// Une session web de démonstration : la table du pilote `database` exige un `payload`, que
/// `SessionRecord` ne lit jamais. Aucun cookie ne la désigne : elle s'affiche, sans plus.
#[model(table = "sessions")]
struct DemoSession {
    id: String,
    user_id: Option<u64>,
    ip_address: Option<String>,
    user_agent: Option<String>,
    payload: String,
    last_activity: Timestamp,
}

/// La fiche de Kofi telle que la maquette la montre (S21 à S24) : invitation acceptée,
/// une session web et l'application iOS, historique de connexions et activité.
async fn kofi_demo(kofi: &User, awa: &User) -> laravel::Result<()> {
    let now = laravel::now();
    let created = kofi.created_at;
    let later = |days: i64, hours: i64| created.saturating_add((days * 24 + hours).hours()).unwrap_or(created);
    let (_, token_hash) = Invitation::new_token();
    create!(Invitation {
        user_id: kofi.id,
        email: &kofi.email,
        token_hash,
        status: InvitationStatus::Accepted,
        invited_by: Some(awa.id),
        expires_at: later(7, 0),
        accepted_at: Some(later(0, 23)),
        revoked_at: None::<Timestamp>,
        created_at: created,
        updated_at: later(0, 23),
    })
    .await?;

    create!(DemoSession {
        id: format!("demo-{}", kofi.id),
        user_id: Some(kofi.id),
        ip_address: Some("41.202.8.77"),
        user_agent: Some(CHROME_WINDOWS),
        payload: "",
        last_activity: now.timestamp(),
    })
    .await?;
    let (plain, _) = Invitation::new_token();
    create!(ApiToken {
        user_id: kofi.id,
        name: "Application iOS",
        token_hash: ApiToken::hash(&plain),
        device: Some("Application iOS"),
        last_used_at: Some(now.minus(3.hours()).timestamp()),
        created_at: now.minus(10.days()).timestamp(),
        updated_at: now.minus(3.hours()).timestamp(),
    })
    .await?;

    let by_awa = Origin {
        actor_id: Some(awa.id),
        ..Origin::system()
    };
    by_awa
        .entry("user.invited")
        .target("user", kofi.id)
        .at(created)
        .record()
        .await?;
    for (role, days) in [("Manager", 0), ("Comptable", 101)] {
        by_awa
            .entry("role.assigned")
            .target("user", kofi.id)
            .after(json!({ "label": role }))
            .at(later(days, 0))
            .record()
            .await?;
    }
    let from = |ip: &str, agent: Option<&str>| Origin {
        actor_id: Some(kofi.id),
        ip_address: Some(ip.to_owned()),
        user_agent: agent.map(str::to_owned),
    };
    from("41.202.8.77", Some(CHROME_WINDOWS))
        .entry("invitation.accepted")
        .target("user", kofi.id)
        .at(later(0, 23))
        .record()
        .await?;
    let failed = Origin {
        actor_id: None,
        ..from("105.112.44.9", Some(FIREFOX_LINUX))
    };
    for minutes in [11 * 24 * 60 + 2, 11 * 24 * 60 + 1] {
        failed
            .entry("auth.login_failed")
            .target("user", kofi.id)
            .after(json!({ "reason": "password" }))
            .at(now.minus(minutes.minutes()).timestamp())
            .record()
            .await?;
    }
    from("102.67.13.4", None)
        .entry("auth.login")
        .target("user", kofi.id)
        .after(json!({ "client": "Application iOS" }))
        .at(now.minus(10.days()).timestamp())
        .record()
        .await?;
    for hours in [27, 3] {
        from("41.202.8.77", Some(CHROME_WINDOWS))
            .entry("auth.login")
            .target("user", kofi.id)
            .after(json!({ "client": "web" }))
            .at(now.minus(hours.hours()).timestamp())
            .record()
            .await?;
    }
    Ok(())
}
