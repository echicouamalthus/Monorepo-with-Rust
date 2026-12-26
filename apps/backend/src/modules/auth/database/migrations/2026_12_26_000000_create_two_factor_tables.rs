use laravel::db::AnyTransaction;

/// Double authentification TOTP (05 §2, D-034, D-053) et 2FA exigée par un rôle (D-117).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("two_factor_secrets", |table| {
            table.id();
            table.foreign_id("user_id").unique().constrained().cascade_on_delete();
            // Chiffré avec la clé de l'application (SEC-05).
            table.text("secret_encrypted");
            // Null : activation commencée mais pas confirmée. La 2FA est active si et seulement
            // si cette date est renseignée.
            table.timestamp("confirmed_at").nullable();
            // Le dernier pas de 30 s accepté : un code ne sert qu'une fois (RFC 6238 §5.2).
            table.big_integer("last_used_step").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("two_factor_recovery_codes", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // SHA-256 du code normalisé (SEC-06).
            table.string("code_hash").length(64);
            // Un code utilisé ne repasse pas (CA-06).
            table.timestamp("used_at").nullable();
        })
        .await?;

    tx.schema()
        .alter("roles", |table| {
            table.boolean("requires_two_factor").default(false);
        })
        .await
}
