use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pages", |table| {
            table.id();
            table.foreign_id("parent_id").nullable().references("pages").null_on_delete();
            table.foreign_id("author_id").references("users").restrict_on_delete();
            table.string("title");
            table.string("slug");
            table.text("content").default("");
            table.string("status").length(20).default("draft");
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.index(["status", "published_at"]);
        })
        .await?;

    // A page's path is its ancestors' slugs, so a slug only has to be unique among siblings; NULLS NOT DISTINCT covers root pages...
    tx.query(
        "CREATE UNIQUE INDEX pages_parent_id_slug_unique ON pages (parent_id, slug) NULLS NOT DISTINCT",
    )
    .statement()
    .await?;

    Ok(())
}
