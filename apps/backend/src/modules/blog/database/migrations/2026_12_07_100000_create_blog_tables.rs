use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Un auteur est une entité à part : il peut être relié à un compte (`user_id`) ou non.
    tx.schema()
        .create("authors", |table| {
            table.id();
            table.foreign_id("user_id").nullable().unique().references("users").null_on_delete();
            table.string("name");
            table.string("slug").unique();
            table.text("bio").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
        })
        .await?;

    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
        })
        .await?;

    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("author_id").constrained();
            table.foreign_id("category_id").nullable().references("categories").null_on_delete();
            table.string("title");
            table.string("slug").unique();
            table.text("summary").nullable();
            // HTML de l'éditeur, nettoyé par `blog::content::sanitize` avant l'enregistrement.
            table.text("content");
            table.string("cover_path").nullable();
            // NULL : brouillon.
            table.timestamp("published_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("post_tag", |table| {
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.unique(["post_id", "tag_id"]);
        })
        .await
}
