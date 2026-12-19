use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media_folders", |table| {
            table.id();
            table.foreign_id("parent_id").nullable().references("media_folders").restrict_on_delete();
            table.string("name");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("media", |table| {
            table.id();
            table.foreign_id("folder_id").nullable().references("media_folders").restrict_on_delete();
            table.foreign_id("author_id").references("users").restrict_on_delete();
            table.string("filename");
            table.string("path").length(1000).unique();
            table.string("mime_type").length(100);
            table.big_integer("size");
            table.integer("width").nullable();
            table.integer("height").nullable();
            table.boolean("has_sizes").default(false);
            table.timestamps();

            table.index(["folder_id", "created_at"]);
        })
        .await?;

    // Folders are directories and files keep their names, so a name is taken within its folder regardless of case:
    // a case-insensitive file system (macOS, say) would otherwise store two files in one place...
    tx.query(
        "CREATE UNIQUE INDEX media_folders_parent_id_name_unique ON media_folders (parent_id, lower(name)) NULLS NOT DISTINCT",
    )
    .statement()
    .await?;
    tx.query("CREATE UNIQUE INDEX media_folder_id_filename_unique ON media (folder_id, lower(filename)) NULLS NOT DISTINCT")
        .statement()
        .await?;

    Ok(())
}
