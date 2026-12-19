use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("category_post", |table| {
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.foreign_id("post_id").constrained().cascade_on_delete();

            table.primary(["category_id", "post_id"]);
            table.index(["post_id"]);
        })
        .await?;

    tx.schema()
        .create("post_tag", |table| {
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();

            table.primary(["post_id", "tag_id"]);
            table.index(["tag_id"]);
        })
        .await
}
