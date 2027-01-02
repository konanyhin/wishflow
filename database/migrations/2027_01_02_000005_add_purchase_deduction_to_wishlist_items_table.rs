use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("wishlist_items", |table| {
            table
                .foreign_uuid("deducted_account_id")
                .nullable()
                .references("savings_accounts")
                .null_on_delete();
            table.big_integer("deducted_minor").nullable();
            table.string("deducted_currency").nullable();
        })
        .await?;

    Ok(())
}
