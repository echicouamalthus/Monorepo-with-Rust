use laravel::db::AnyTransaction;

/// Journal d'audit (05 §3.5). Pas de clé étrangère : le journal survit à tout.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table.timestamp("occurred_at").use_current().index();
            table.string("code").length(60).index();
            table.enumeration("actor_type", ["user", "system", "api_key"]);
            table.big_integer("actor_id").nullable();
            table.big_integer("impersonator_id").nullable();
            table.string("target_type").nullable();
            table.big_integer("target_id").nullable();
            table.jsonb("before").nullable();
            table.jsonb("after").nullable();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.index(["target_type", "target_id", "occurred_at"]);
            table.index(["actor_id", "occurred_at"]);
        })
        .await
}
