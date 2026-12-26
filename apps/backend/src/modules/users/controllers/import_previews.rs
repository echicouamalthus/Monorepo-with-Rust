//! S26 « Vérification » : lire le fichier choisi sans rien créer.

use laravel::prelude::*;

use crate::modules::users::contracts::ImportPreview;
use crate::modules::users::imports;
use crate::modules::users::validators::PreviewImport;

/// `POST /admin/users/imports/preview` : l'aperçu part dans le flash `import_preview`.
pub async fn store(Valid(input): Valid<PreviewImport>) -> laravel::Result<Redirect> {
    let bytes = input.file.bytes().await?;
    let checked = imports::check(&bytes).await?;

    Ok(Redirect::back().with(
        "import_preview",
        ImportPreview {
            file_name: input.file.client_name().to_owned(),
            lines: checked.lines as u64,
            size_kb: input.file.size().div_ceil(1024),
            columns: checked.columns,
            ready: checked.ready.len() as u64,
            ignored: checked.ignored,
        },
    ))
}
