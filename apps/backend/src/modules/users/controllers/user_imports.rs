//! S26 : importer les lignes prêtes du fichier (D-057).

use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::users::actions::import_users;
use crate::modules::users::contracts::ImportResult;
use crate::modules::users::imports;
use crate::modules::users::validators::ImportUsers;

/// `POST /admin/users/imports` : le fichier est relu et revérifié ; le résultat part dans le
/// flash `import_result` (E22).
pub async fn store(
    Authenticated(me): Authenticated<User>,
    form: ValidRequest<ImportUsers>,
) -> laravel::Result<Redirect> {
    let (input, request) = form.into_parts();
    let checked = imports::check(&input.file.bytes().await?).await?;
    let created = import_users::handle(
        &me,
        &checked,
        input.file.client_name(),
        input.mode == "invite",
        &Origin::from_request(&request, Some(me.id)),
    )
    .await?;

    Ok(Redirect::back().with(
        "import_result",
        ImportResult {
            created: created as u64,
            mode: input.mode,
            ignored: checked.ignored,
        },
    ))
}
