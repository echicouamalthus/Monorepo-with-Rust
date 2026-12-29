use laravel::db::AnyTransaction;

/// Paramètres de l'organisation (05 §3.6, D-078) : une ligne par clé modifiée, les autres
/// prennent la valeur par défaut déclarée dans `settings/enums/setting_key.rs`.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.string("key").length(100).primary();
            table.jsonb("value");
            table.foreign_id("updated_by").nullable().references("users").null_on_delete();
            table.timestamp("updated_at").use_current();
        })
        .await
}
