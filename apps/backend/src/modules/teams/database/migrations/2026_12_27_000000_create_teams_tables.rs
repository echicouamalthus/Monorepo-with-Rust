use laravel::db::AnyTransaction;

/// Équipes et leurs membres (05 §3.3). Le rôle hérité n'est pas stocké : il se calcule à partir
/// de `team_user` et de `teams.default_role_id` (RG-07).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("teams", |table| {
            table.id();
            // Unique sans casse : index sur `lower(name)` plus bas (la saisie du nom de M34, D-041).
            table.string("name").length(100);
            table.text("description").nullable();
            // Une icône de `teams::icons::CHOICES` (M30, M31).
            table.string("icon").length(50).nullable();
            // RG-10 : un rôle par défaut ne se supprime pas.
            table.foreign_id("default_role_id").nullable().references("roles").no_action_on_delete();
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await?;
    tx.query("CREATE UNIQUE INDEX teams_name_lower_unique ON teams (lower(name))")
        .statement()
        .await?;

    tx.schema()
        .create("team_user", |table| {
            table.id();
            // RG-11 : supprimer l'équipe retire ses membres, donc leurs héritages.
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // Le responsable (FR-072) : on ne le retire pas sans en désigner un autre (RG-24).
            table.boolean("is_lead").default(false);
            table.timestamps();
            table.unique(["team_id", "user_id"]);
            table.index(["user_id"]);
        })
        .await
}
