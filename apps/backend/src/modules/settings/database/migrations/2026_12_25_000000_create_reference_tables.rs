use laravel::db::AnyTransaction;

/// Listes de référence (05 §3.6, D-086). Les quatre listes du socle sont créées ici ; leurs
/// valeurs de démonstration viennent du seeder `references_demo`.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reference_lists", |table| {
            table.string("code").length(50).primary();
            table.boolean("system").default(false);
        })
        .await?;

    tx.query(
        "INSERT INTO reference_lists (code, system) VALUES \
         ('job_titles', true), ('sites', true), ('suspension_reasons', true), ('departure_reasons', true)",
    )
    .statement()
    .await?;

    tx.schema()
        .create("reference_values", |table| {
            table.id();
            table.string("list_code").length(50);
            table.foreign(["list_code"]).references("reference_lists", ["code"]).cascade_on_delete();
            table.string("code").length(50);
            table.string("label_fr");
            table.string("label_en");
            table.integer("position").default(0);
            table.boolean("active").default(true);
            table.timestamps();
            table.unique(["list_code", "code"]);
        })
        .await
}
