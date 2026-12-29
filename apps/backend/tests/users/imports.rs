//! S26 : import CSV d'utilisateurs (D-057, CA-11, SEC-12).

use app::modules::audit::AuditLogEntry;
use app::modules::auth::{Role, User, UserStatus};
use app::modules::settings::{ReferenceList, ReferenceValue};
use app::modules::teams::models::{Team, TeamMember};
use app::modules::users::mail::Notice;
use app::modules::users::models::{Invitation, UserProfile};
use laravel::http::client::Attachment;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

const IMPORTER: &[&str] = &["admin.access", "users.view", "users.import"];

async fn job_title(label: &str) -> laravel::Result<ReferenceValue> {
    create!(ReferenceValue {
        list_code: ReferenceList::JobTitles.code(),
        code: "COMPTABLE",
        label_fr: label,
        label_en: "Accountant",
        position: 1,
        active: true,
    })
    .await
}

fn csv(text: &str) -> Attachment {
    Attachment::from_data(text.as_bytes().to_vec(), "utilisateurs.csv")
}

/// Dix lignes dont deux invalides (CA-11) : un email déjà pris, un poste inconnu.
fn ten_lines() -> String {
    let mut text = String::from("\u{feff}prenom;nom;email;poste;equipe;role\n");
    for index in 1..=8 {
        text.push_str(&format!(
            "Prénom{index};Nom{index};p{index}@exemple.com;Comptable;Finance;Comptable\n"
        ));
    }
    text.push_str("Zoé;Martin;pris@exemple.com;Comptable;Finance;\n");
    text.push_str("Yann;Kouassi;yann@exemple.com;Comptable senior;;\n");
    text
}

#[laravel::test]
async fn the_preview_lists_columns_ready_lines_and_rejections(app: Application) -> laravel::Result<()> {
    let importer = User::factory().with_role("rh", IMPORTER).create().await?;
    create!(User::factory() { email: "pris@exemple.com" }).await?;
    create!(Team { name: "Finance" }).await?;
    job_title("Comptable").await?;
    Role::named("accountant", "Comptable", false).await?;

    let response = app
        .post("/admin/users/imports/preview")
        .acting_as(&importer)
        .from("/admin/users")
        .attach("file", csv(&ten_lines()))
        .await;
    response.assert_redirect_to("/admin/users");
    let preview = response.session("import_preview").expect("l'aperçu").clone();
    assert_eq!(preview["file_name"], "utilisateurs.csv");
    assert_eq!(preview["lines"], 10);
    assert_eq!(preview["ready"], 8);
    assert_eq!(
        preview["columns"][0],
        json!({ "source": "prenom, nom", "field": "users.import.field_name", "ok": true })
    );
    assert_eq!(preview["columns"][1]["ok"], false, "email : une ligne ignorée");
    assert_eq!(preview["columns"][2]["ok"], false, "poste : une ligne ignorée");
    assert_eq!(preview["columns"][3]["ok"], true);
    assert_eq!(
        preview["ignored"],
        json!([
            { "line": 10, "reason": "users.import.reason_email_taken" },
            { "line": 11, "reason": "users.import.reason_job_title?value=Comptable%20senior" },
        ])
    );
    assert_eq!(User::query().count().await?, 2, "l'aperçu ne crée rien");
    Ok(())
}

#[laravel::test]
async fn importing_ten_lines_with_two_invalid_invites_eight_people(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let importer = User::factory().with_role("rh", IMPORTER).create().await?;
    create!(User::factory() { email: "pris@exemple.com" }).await?;
    let finance = create!(Team { name: "Finance" }).await?;
    let title = job_title("Comptable").await?;
    let accountant = Role::named("accountant", "Comptable", false).await?;

    let response = app
        .post("/admin/users/imports")
        .acting_as(&importer)
        .from("/admin/users")
        .attach("file", csv(&ten_lines()))
        .form([("mode", "invite")])
        .await;
    response.assert_redirect_to("/admin/users");
    let result = response.session("import_result").expect("le résultat").clone();
    assert_eq!(result["created"], 8);
    assert_eq!(result["mode"], "invite");
    assert_eq!(result["ignored"].as_array().map(Vec::len), Some(2));

    let first = User::first_where(User::email.eq("p1@exemple.com"))
        .await?
        .expect("importé");
    assert_eq!(first.status, UserStatus::Invited);
    assert_eq!(
        (first.first_name.as_str(), first.last_name.as_str()),
        ("Prénom1", "Nom1")
    );
    assert_eq!(
        first
            .roles()
            .get()
            .await?
            .iter()
            .map(|role| role.id)
            .collect::<Vec<_>>(),
        [accountant.id]
    );
    assert_eq!(
        UserProfile::of(first.id)
            .await?
            .and_then(|profile| profile.job_title_id),
        Some(title.id)
    );
    assert!(Invitation::pending_for(first.id).await?.is_some());
    assert_eq!(
        TeamMember::query()
            .filter(TeamMember::team_id.eq(finance.id))
            .count()
            .await?,
        8,
        "les comptes importés rejoignent l'équipe de leur ligne"
    );
    assert!(User::first_where(User::email.eq("yann@exemple.com")).await?.is_none());
    mail.assert_sent_times::<Notice>(8);

    let imported = AuditLogEntry::query()
        .filter(AuditLogEntry::code.eq("user.imported"))
        .get()
        .await?;
    assert_eq!(imported.len(), 1, "un seul user.imported par fichier");
    assert_eq!(
        AuditLogEntry::query()
            .filter(AuditLogEntry::code.eq("user.invited"))
            .count()
            .await?,
        8
    );
    Ok(())
}

#[laravel::test]
async fn importing_without_invitation_sends_nothing(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let importer = User::factory().with_role("rh", IMPORTER).create().await?;

    app.post("/admin/users/imports")
        .acting_as(&importer)
        .from("/admin/users")
        .attach("file", csv("Nom complet,E-mail\nAwa Mensah,awa@exemple.com\n"))
        .form([("mode", "silent")])
        .await
        .assert_redirect_to("/admin/users");

    let awa = User::first_where(User::email.eq("awa@exemple.com"))
        .await?
        .expect("créée");
    assert_eq!((awa.first_name.as_str(), awa.last_name.as_str()), ("Awa", "Mensah"));
    assert_eq!(awa.status, UserStatus::Invited);
    assert!(Invitation::pending_for(awa.id).await?.is_none());
    mail.assert_sent_times::<Notice>(0);
    Ok(())
}

#[laravel::test]
async fn a_file_that_is_not_a_users_csv_is_refused(app: Application) -> laravel::Result<()> {
    let importer = User::factory().with_role("rh", IMPORTER).create().await?;
    let preview = |attachment: Attachment| {
        app.post("/admin/users/imports/preview")
            .acting_as(&importer)
            .from("/admin/users")
            .attach("file", attachment)
    };

    preview(Attachment::from_data(b"email\na@b.ci\n".to_vec(), "liste.xlsx"))
        .await
        .assert_redirect_back_with_errors(&["file"]);
    preview(csv("prenom,nom\nAwa,Mensah\n"))
        .await
        .assert_invalid_messages(&[("file", "users.import.bad_format")]);
    preview(Attachment::from_data(vec![b'e', b'm', 0xff, 0xfe], "latin.csv"))
        .await
        .assert_invalid_messages(&[("file", "users.import.bad_format")]);

    let mut big = String::from("email\n");
    for index in 0..1001 {
        big.push_str(&format!("p{index}@exemple.com\n"));
    }
    preview(csv(&big))
        .await
        .assert_invalid_messages(&[("file", "users.import.too_large?max=1000")]);
    Ok(())
}

#[laravel::test]
async fn importing_needs_users_import(app: Application) -> laravel::Result<()> {
    let inviter = User::factory()
        .with_role("rh", &["admin.access", "users.view", "users.invite"])
        .create()
        .await?;

    app.post("/admin/users/imports/preview")
        .acting_as(&inviter)
        .attach("file", csv("email\na@exemple.com\n"))
        .await
        .assert_forbidden();
    Ok(())
}
