use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
            table.foreign_id("featured_media_id").nullable().references("media").null_on_delete();
        })
        .await
}
