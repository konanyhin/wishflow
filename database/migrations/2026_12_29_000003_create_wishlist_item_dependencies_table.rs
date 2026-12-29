use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wishlist_item_dependencies", |table| {
            table.id();
            table.foreign_uuid("household_id").constrained().cascade_on_delete();
            table.foreign_uuid("item_id").references("wishlist_items").cascade_on_delete();
            table
                .foreign_uuid("required_item_id")
                .references("wishlist_items")
                .cascade_on_delete();
            table.timestamps();

            table.unique(["item_id", "required_item_id"]);
            table.index(["household_id", "item_id"]);
            table.index(["required_item_id"]);
        })
        .await?;

    Ok(())
}
