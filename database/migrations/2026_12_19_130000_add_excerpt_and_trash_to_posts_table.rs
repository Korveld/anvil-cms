use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
            table.text("excerpt").default("");
            table.timestamp("deleted_at").nullable().index();
        })
        .await
}
