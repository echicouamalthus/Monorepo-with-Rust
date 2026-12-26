use laravel::db::{AnyTransaction, col};

/// Profil, suspensions, désactivations et invitations (05 §3.2). Les motifs et les postes pointent vers
/// `reference_values` (module `settings`), que la base refuse de supprimer tant qu'ils servent (RG-12).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_profiles", |table| {
            table.foreign_id("user_id").primary().constrained().cascade_on_delete();
            table.foreign_id("job_title_id").nullable().references("reference_values").no_action_on_delete();
            table.foreign_id("site_id").nullable().references("reference_values").no_action_on_delete();
            table.foreign_id("manager_id").nullable().references("users").null_on_delete();
            // Jamais son propre responsable (RG-25).
            table.check("user_profiles_manager_check", col("manager_id").ne(col("user_id")));
        })
        .await?;

    tx.schema()
        .create("suspensions", |table| {
            table.id();
            table.foreign_id("user_id").index().constrained().cascade_on_delete();
            table.foreign_id("reason_id").references("reference_values").no_action_on_delete();
            table.text("comment").nullable();
            table.timestamp("starts_at");
            table.timestamp("ends_at").nullable();
            table.foreign_id("suspended_by").nullable().references("users").null_on_delete();
            table.timestamp("lifted_at").nullable();
            table.foreign_id("lifted_by").nullable().references("users").null_on_delete();
            table.check(
                "suspensions_ends_at_check",
                col("ends_at").is_null() | col("ends_at").gt(col("starts_at")),
            );
        })
        .await?;

    tx.schema()
        .create("deactivations", |table| {
            table.id();
            table.foreign_id("user_id").index().constrained().cascade_on_delete();
            table.foreign_id("reason_id").references("reference_values").no_action_on_delete();
            table.text("comment").nullable();
            table.timestamp("deactivated_at");
            table.foreign_id("deactivated_by").nullable().references("users").null_on_delete();
            table.timestamp("reactivated_at").nullable();
            table.foreign_id("reactivated_by").nullable().references("users").null_on_delete();
        })
        .await?;

    // Le compte `invited` existe dès l'invitation (05 §7) : ses rôles et son téléphone y sont
    // déjà. Seule l'empreinte du jeton est gardée (SEC-06).
    tx.schema()
        .create("invitations", |table| {
            table.id();
            table.foreign_id("user_id").index().constrained().cascade_on_delete();
            table.string("email");
            table.string("token_hash").length(64).unique();
            table
                .enumeration("status", ["pending", "accepted", "expired", "revoked"])
                .default("pending");
            table.foreign_id("invited_by").nullable().references("users").null_on_delete();
            table.timestamp("expires_at");
            table.timestamp("accepted_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamps();
        })
        .await?;

    // Une seule invitation en attente par adresse (RG-02).
    tx.query("CREATE UNIQUE INDEX invitations_pending_email_unique ON invitations (lower(email)) WHERE status = 'pending'")
        .statement()
        .await?;
    Ok(())
}
