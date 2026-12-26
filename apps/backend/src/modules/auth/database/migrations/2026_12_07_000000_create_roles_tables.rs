use laravel::db::{AnyTransaction, col};

/// Rôles, attributions et droits (05 §2, D-080).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name").unique();
            table.string("label");
            table.text("description").nullable();
            table.boolean("is_super").default(false);
            // Rôle système : ni supprimable ni renommable (D-089).
            table.boolean("is_system").default(false);
            table.timestamps();
            // Seul un rôle système peut être super.
            table.check("roles_super_is_system_check", col("is_super").eq(false) | col("is_system").eq(true));
        })
        .await?;

    tx.schema()
        .create("role_user", |table| {
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("assigned_by").nullable().references("users").null_on_delete();
            table.timestamp("created_at").nullable();
            table.unique(["role_id", "user_id"]);
        })
        .await?;

    tx.schema()
        .create("role_capability", |table| {
            table.id();
            table.foreign_id("role_id").constrained().cascade_on_delete();
            // `<domaine>.<action>`, déclaré dans le code du module (`Capability::name`).
            table.string("capability").length(100);
            // Portée du droit (D-032) ; l'éditeur ne propose que celles admises par le droit (05 §4).
            table.enumeration("scope", ["own", "team", "all"]).default("all");
            table.unique(["role_id", "capability"]);
        })
        .await
}
