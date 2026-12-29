use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("username").nullable().unique();
        })
        .await?;

    tx.schema()
        .alter("wishlist_items", |table| {
            table.boolean("is_public").default(false);
            table.index(["is_public", "status"]);
        })
        .await?;

    Ok(())
}
