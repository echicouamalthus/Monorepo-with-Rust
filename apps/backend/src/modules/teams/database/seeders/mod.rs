use laravel::db::seeder;
use laravel::model::create;
use serde_json::json;

use crate::modules::auth::{Role, User};
use crate::modules::core::audit::Origin;
use crate::modules::teams::icons;
use crate::modules::teams::models::{Team, TeamMember};

/// Une équipe de la maquette « 08 · Équipes » : nom, description, icône, rôle par défaut
/// (nom technique), responsable puis membres (adresses des comptes de démo).
struct Demo {
    name: &'static str,
    description: &'static str,
    icon: &'static str,
    role: &'static str,
    lead: Option<&'static str>,
    members: &'static [&'static str],
}

/// L'Administrateur de la maquette (Direction) est un rôle super, qu'une équipe ne donne pas :
/// la Direction reçoit Manager.
const TEAMS: [Demo; 7] = [
    Demo {
        name: "Direction",
        description: "Pilotage et décisions stratégiques.",
        icon: "crown",
        role: "manager-ops",
        lead: Some("awa.mensah@mzgroupe.ci"),
        members: &["jean.koffi@mzgroupe.ci"],
    },
    Demo {
        name: "Finance",
        description: "Comptabilité, facturation et trésorerie.",
        icon: "landmark",
        role: "accountant",
        lead: Some("kofi.diallo@mzgroupe.ci"),
        members: &["fatou.ndiaye@mzgroupe.ci"],
    },
    Demo {
        name: "Technique",
        description: "Développement, infrastructure et données.",
        icon: "code-xml",
        role: "developer",
        lead: Some("ibrahim.sow@mzgroupe.ci"),
        members: &[],
    },
    Demo {
        name: "Ventes",
        description: "Prospection, devis et suivi client.",
        icon: "handshake",
        role: "sales",
        lead: Some("yao.kouassi@mzgroupe.ci"),
        members: &[],
    },
    Demo {
        name: "Support",
        description: "Assistance aux clients et aux équipes.",
        icon: "life-buoy",
        role: "support",
        lead: Some("mariam.traore@mzgroupe.ci"),
        members: &[],
    },
    Demo {
        name: "Ressources humaines",
        description: "Recrutement, contrats et congés.",
        icon: "heart-handshake",
        role: "hr",
        lead: None,
        members: &[],
    },
    Demo {
        name: "Logistique",
        description: "Stock, livraisons et entrepôts.",
        icon: "truck",
        role: "warehouse",
        lead: Some("moussa.kone@mzgroupe.ci"),
        members: &[],
    },
];

async fn account(email: &str) -> laravel::Result<Option<User>> {
    User::query().filter(User::email.eq(email)).first().await
}

/// Les équipes de la maquette, après `users_demo` (comptes et rôles). Peut être relancé : une
/// équipe qui existe déjà est laissée telle quelle.
#[seeder]
pub async fn teams_demo() -> laravel::Result<()> {
    let author = account("awa.mensah@mzgroupe.ci").await?;
    for demo in &TEAMS {
        if Team::name_taken(demo.name, None).await? {
            continue;
        }
        let role = Role::query().filter(Role::name.eq(demo.role)).first().await?;
        let icon = icons::bundled(demo.icon);
        let team = create!(Team {
            name: demo.name,
            description: Some(demo.description),
            icon: icon.as_ref().map(|icon| icon.name.as_str()),
            icon_svg: icon.as_ref().map(|icon| icon.svg.as_str()),
            default_role_id: role.as_ref().map(|role| role.id),
        })
        .await?;
        let origin = Origin {
            actor_id: author.as_ref().map(|author| author.id),
            ..Origin::system()
        };
        origin
            .entry("team.created")
            .target("team", team.id)
            .after(json!({ "name": team.name, "default_role": role.as_ref().map(|role| &role.label) }))
            .record()
            .await?;

        let lead = match demo.lead {
            Some(email) => account(email).await?,
            None => None,
        };
        if let Some(lead) = &lead {
            create!(TeamMember {
                team_id: team.id,
                user_id: lead.id,
                is_lead: true,
            })
            .await?;
        }
        for email in demo.members {
            let Some(user) = account(email).await? else {
                continue;
            };
            create!(TeamMember {
                team_id: team.id,
                user_id: user.id,
                is_lead: false,
            })
            .await?;
            Origin {
                actor_id: lead.as_ref().map(|lead| lead.id),
                ..Origin::system()
            }
            .entry("team.member_added")
            .target("team", team.id)
            .after(json!({ "member": user.name, "user_id": user.id }))
            .record()
            .await?;
        }
    }
    Ok(())
}
