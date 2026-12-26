use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("api_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            // SHA-256 en hexadécimal : le jeton en clair n'est jamais stocké.
            table.string("token_hash").length(64).unique();
            // Appareil déclaré à la connexion mobile, affiché dans les sessions (S23, S62).
            table.string("device").nullable();
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await
}
