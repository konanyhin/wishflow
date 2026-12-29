use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.text("two_factor").nullable();
        })
        .await?;

    tx.schema()
        .create("households", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("base_currency").default("PLN");
            table.string("display_currency").default("USD");
            table.string("secondary_currency").default("UAH");
            table.big_integer("debt_minor").default(0);
            table.string("invite_code").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("household_members", |table| {
            table.id();
            table.foreign_uuid("household_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("role").default("member");
            table.timestamps();

            table.unique(["household_id", "user_id"]);
        })
        .await?;

    tx.schema()
        .create("exchange_rates", |table| {
            table.id();
            table.foreign_uuid("household_id").constrained().cascade_on_delete();
            table.string("base_currency");
            table.string("quote_currency");
            table.decimal("rate", 14, 6);
            table.boolean("is_manual").default(false);
            table.timestamp("fetched_at");
            table.timestamps();

            table.unique(["household_id", "base_currency", "quote_currency"]);
        })
        .await?;

    tx.schema()
        .create("cashflow_items", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("household_id").constrained().cascade_on_delete();
            table.foreign_id("created_by_id").references("users").cascade_on_delete();
            table.string("kind");
            table.string("name");
            table.big_integer("amount_minor").default(0);
            table.string("currency").default("PLN");
            table.string("frequency").default("monthly");
            table.string("category").nullable();
            table.boolean("is_active").default(true);
            table.text("notes").nullable();
            table.timestamps();

            table.index(["household_id", "kind"]);
        })
        .await?;

    tx.schema()
        .create("savings_accounts", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("household_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("currency").default("PLN");
            table.big_integer("balance_minor").default(0);
            table.string("account_type").default("bank");
            table.boolean("include_in_total").default(true);
            table.timestamps();

            table.index(["household_id"]);
        })
        .await?;

    tx.schema()
        .create("wishlist_groups", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("household_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("priority").default("optional");
            table.date("target_date").nullable();
            table.integer("position").default(0);
            table.timestamps();

            table.index(["household_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("wishlist_items", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("household_id").constrained().cascade_on_delete();
            table.foreign_uuid("group_id").references("wishlist_groups").cascade_on_delete();
            table.foreign_id("added_by_id").references("users").cascade_on_delete();
            table.foreign_id("assigned_to_id").nullable().references("users").null_on_delete();
            table.string("name");
            table.integer("quantity").default(1);
            table.big_integer("unit_price_minor").default(0);
            table.string("currency").default("PLN");
            table.text("url").nullable();
            table.text("image_url").nullable();
            table.string("status").default("planned");
            table.integer("position").default(0);
            table.text("notes").nullable();
            table.timestamp("purchased_at").nullable();
            table.timestamps();

            table.index(["household_id", "status", "position"]);
            table.index(["group_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("activity_logs", |table| {
            table.id();
            table.foreign_uuid("household_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("action");
            table.string("summary");
            table.timestamp("created_at");

            table.index(["household_id", "created_at"]);
        })
        .await?;

    Ok(())
}
