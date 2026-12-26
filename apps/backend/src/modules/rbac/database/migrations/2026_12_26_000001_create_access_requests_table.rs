use laravel::db::AnyTransaction;

/// Demandes d'accès (05 §2, D-045, D-120) : envoyées depuis l'écran 403 (M06), traitées dans
/// S43 (M45) en attribuant un rôle ou en refusant.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("access_requests", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // Le droit qui manquait ; absent si l'écran refusé ne le disait pas.
            table.string("capability").length(100).nullable();
            // L'écran demandé, et son nom dans la barre (clés de traduction).
            table.text("path");
            table.string("screen").length(200).nullable();
            table.text("message").nullable();
            table.enumeration("status", ["sent", "granted", "refused"]).default("sent");
            table.foreign_id("handled_by").nullable().references("users").null_on_delete();
            table.foreign_id("granted_role_id").nullable().references("roles").null_on_delete();
            // Le message de M45 au demandeur, transmis quand les notifications existeront (T7-02).
            table.text("response_message").nullable();
            table.timestamp("handled_at").nullable();
            table.timestamps();
            table.index(["status", "created_at"]);
            table.index(["user_id", "status"]);
        })
        .await
}
