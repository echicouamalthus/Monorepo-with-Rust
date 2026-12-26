use laravel::db::AnyTransaction;

/// D-122 : le dessin de l'icône choisie sur Iconify, nettoyé puis copié ici, pour que l'affichage
/// des équipes ne dépende jamais d'Iconify. `teams.icon` garde son nom (`lucide:…`).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("teams", |table| {
            table.text("icon_svg").nullable();
        })
        .await
}
