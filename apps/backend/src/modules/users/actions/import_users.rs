use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::create;
use serde_json::json;

use crate::modules::auth::{User, UserStatus};
use crate::modules::core::audit::Origin;
use crate::modules::users::imports::CheckedFile;
use crate::modules::users::invitations;
use crate::modules::users::models::UserProfile;

/// S26 (D-057, CA-11) : chaque ligne prête devient un compte `invited`. `invite` lui envoie
/// son lien (`user.invited`) ; sinon le compte attend d'être invité depuis la liste. Un seul
/// `user.imported` résume le fichier (05 §6). Renvoie le nombre de comptes créés.
pub async fn handle(
    actor: &User,
    file: &CheckedFile,
    file_name: &str,
    invite: bool,
    origin: &Origin,
) -> laravel::Result<usize> {
    db::transaction(async |_| {
        for row in &file.ready {
            let user = create!(User {
                name: User::full_name(&row.first_name, &row.last_name),
                first_name: &row.first_name,
                last_name: &row.last_name,
                email: &row.email,
                phone: row.phone.as_deref(),
                password: None::<PasswordHash>,
                status: UserStatus::Invited,
            })
            .await?;
            if row.job_title_id.is_some() || row.site_id.is_some() {
                create!(UserProfile {
                    user_id: user.id,
                    job_title_id: row.job_title_id,
                    site_id: row.site_id,
                    manager_id: None::<u64>,
                })
                .await?;
            }
            user.roles().sync(&row.role_ids).await?;
            if invite {
                invitations::issue(&user, actor).await?;
                origin
                    .entry("user.invited")
                    .target("user", user.id)
                    .after(json!({ "email": user.email, "import": file_name }))
                    .record()
                    .await?;
            }
        }
        origin
            .entry("user.imported")
            .after(json!({
                "file": file_name,
                "created": file.ready.len(),
                "rejected": file.ignored.len(),
                "invited": invite,
            }))
            .record()
            .await?;
        Ok(file.ready.len())
    })
    .await
}
