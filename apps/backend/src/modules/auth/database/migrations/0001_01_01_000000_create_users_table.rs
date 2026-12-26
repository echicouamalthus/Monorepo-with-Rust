use laravel::db::AnyTransaction;

/// Table `users` (05 §2, D-080 : la migration d'origine est modifiée, la base recréée).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            // Nom complet, tenu à jour depuis le prénom et le nom (D-110).
            table.string("name");
            table.string("first_name");
            table.string("last_name");
            // Unique sans casse : index sur `lower(email)` plus bas (RG-02).
            table.string("email");
            table.timestamp("email_verified_at").nullable();
            // Null tant qu'un invité n'a pas choisi le sien (S05).
            table.string("password").nullable();
            // Mot de passe temporaire à changer à la prochaine connexion (S07, D-114).
            table.boolean("must_change_password").default(false);
            table.remember_token();
            // Transitions permises : 05 §7 (D-085).
            table
                .enumeration("status", ["invited", "active", "suspended", "deactivated"])
                .default("active");
            // Null : la valeur de l'organisation (langue, fuseau IANA, thème).
            table.enumeration("locale", ["fr", "en"]).nullable();
            table.string("timezone").length(64).nullable();
            table.enumeration("theme", ["dark", "light"]).nullable();
            // E.164 ; unique quand il est renseigné (RG-26, D-106).
            table.string("phone").length(20).nullable();
            // Photo de profil sur le disque `public`, servie à `/storage/<avatar_path>`.
            table.string("avatar_path").nullable();
            table.timestamp("last_login_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.query("CREATE UNIQUE INDEX users_email_lower_unique ON users (lower(email))")
        .statement()
        .await?;
    tx.query("CREATE UNIQUE INDEX users_phone_unique ON users (phone) WHERE phone IS NOT NULL")
        .statement()
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
