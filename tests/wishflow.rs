use app::models::{
    ActivityLog, ExchangeRate, Household, HouseholdMember, HouseholdRole, SavingsAccount, User, WishlistGroup,
    WishlistItem, WishlistItemDependency, WishlistStatus,
};
use app::services::finance::{build_rate_map, convert_minor, format_amount, refresh_all_households_rates};
use app::services::household::{HOUSEHOLD_COOKIE, create_household_with_defaults};
use app::services::product_parser::fetch_url_metadata;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::Date;
use serde_json::json;
use tokio::sync::Notify;

#[laravel::test]
async fn guests_see_landing_and_are_redirected_from_dashboard(app: Application) {
    app.get("/").await.assert_ok();
    app.get("/dashboard").await.assert_redirect();
    app.get("/login").await.assert_ok();
    app.get("/register").await.assert_ok();
}

#[laravel::test]
async fn first_run_registration_and_invite_only_protection(app: Application) {
    // 1. First user registers openly and gets a default household
    app.post("/register")
        .json(json!({
            "name": "Arsenii",
            "email": "arsenii@example.com",
            "password": "super-secret-password",
            "household_name": "Main Home"
        }))
        .await
        .assert_redirect();

    let household = Household::first_where(Household::name.eq("Main Home"))
        .await
        .unwrap()
        .expect("household should exist");

    // 2. Second user without invite code is rejected
    app.post("/register")
        .json(json!({
            "name": "Intruder",
            "email": "intruder@example.com",
            "password": "super-secret-password"
        }))
        .await
        .assert_unprocessable();

    // 3. Second user WITH valid invite code joins the same household
    app.post("/register")
        .json(json!({
            "name": "Partner",
            "email": "partner@example.com",
            "password": "super-secret-password",
            "invite_code": household.invite_code
        }))
        .await
        .assert_redirect();

    assert_eq!(User::query().count().await.unwrap(), 2);
}

#[laravel::test]
async fn authenticated_household_pages_and_crud_work(app: Application) {
    // Register first user
    app.post("/register")
        .json(json!({
            "name": "Tester",
            "email": "tester@example.com",
            "password": "super-secret-password",
            "household_name": "Test Home"
        }))
        .await
        .assert_redirect();

    let user = User::first_where(User::email.eq("tester@example.com"))
        .await
        .unwrap()
        .expect("user should exist");

    // Authenticated users visiting / redirect to /dashboard; all core pages render cleanly
    app.get("/").acting_as(&user).await.assert_redirect();
    app.get("/dashboard").acting_as(&user).await.assert_ok();
    app.get("/wishlist").acting_as(&user).await.assert_ok();
    app.get("/cashflow").acting_as(&user).await.assert_ok();
    app.get("/savings").acting_as(&user).await.assert_ok();
    app.get("/settings").acting_as(&user).await.assert_ok();

    // Add recurring income & expense
    app.post("/cashflow")
        .acting_as(&user)
        .json(json!({
            "kind": "income",
            "name": "Salary",
            "amount_minor": 644000,
            "currency": "PLN",
            "frequency": "monthly",
            "is_active": true
        }))
        .await
        .assert_redirect();

    app.post("/cashflow")
        .acting_as(&user)
        .json(json!({
            "kind": "expense",
            "name": "Rent",
            "amount_minor": 265000,
            "currency": "PLN",
            "frequency": "monthly",
            "is_active": true
        }))
        .await
        .assert_redirect();

    // Add a wishlist item into the default Must Have group
    let group = WishlistGroup::query().first().await.unwrap().expect("starter group");
    app.post("/wishlist/items")
        .acting_as(&user)
        .json(json!({
            "group_id": group.id,
            "name": "Shure MV7+",
            "quantity": 1,
            "unit_price_minor": 120000,
            "currency": "PLN"
        }))
        .await
        .assert_redirect();

    // Dashboard renders cleanly with populated waterfall
    app.get("/dashboard").acting_as(&user).await.assert_ok();
}

#[laravel::test]
async fn public_wishlist_shows_only_public_planned_items_to_guests(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "Arsenii",
            "email": "public-test@example.com",
            "password": "super-secret-password",
            "household_name": "Gift Home"
        }))
        .await
        .assert_redirect();

    let user = User::first_where(User::email.eq("public-test@example.com"))
        .await
        .unwrap()
        .expect("user should exist");
    let username = user.username.clone().expect("username should be auto-generated");

    let group = WishlistGroup::query().first().await.unwrap().expect("starter group");

    // Add one public item and one private item
    app.post("/wishlist/items")
        .acting_as(&user)
        .json(json!({
            "group_id": group.id,
            "name": "OLED TV",
            "quantity": 1,
            "unit_price_minor": 499900,
            "currency": "PLN",
            "is_public": true
        }))
        .await
        .assert_redirect();

    app.post("/wishlist/items")
        .acting_as(&user)
        .json(json!({
            "group_id": group.id,
            "name": "Secret Private Item",
            "quantity": 1,
            "unit_price_minor": 10000,
            "currency": "PLN",
            "is_public": false
        }))
        .await
        .assert_redirect();

    // Guest can view /u/{username} and sees OLED TV, not Secret Private Item
    let response = app.get(format!("/u/{username}")).await;
    response.assert_ok();
    response.assert_see("OLED TV");
    response.assert_dont_see("Secret Private Item");

    // Unknown slug returns 404
    app.get("/u/nonexistent-user-xyz").await.assert_not_found();

    // User can update their public slug
    app.put("/settings/public-profile")
        .acting_as(&user)
        .json(json!({ "username": "arsenii-gifts" }))
        .await
        .assert_redirect();

    app.get("/u/arsenii-gifts").await.assert_ok();
}

#[laravel::test]
async fn wishlist_groups_can_be_reordered(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "Reorder User",
            "email": "reorder@example.com",
            "password": "super-secret-password",
            "household_name": "Reorder Home"
        }))
        .await
        .assert_redirect();

    let user = User::first_where(User::email.eq("reorder@example.com"))
        .await
        .unwrap()
        .expect("user should exist");

    let groups = WishlistGroup::query()
        .order_by(WishlistGroup::position.asc())
        .get()
        .await
        .unwrap();
    assert!(groups.len() >= 2);
    let reversed_ids: Vec<_> = groups.iter().rev().map(|g| g.id).collect();

    app.post("/wishlist/groups/reorder")
        .acting_as(&user)
        .json(json!({ "group_ids": reversed_ids }))
        .await
        .assert_redirect();

    let reordered = WishlistGroup::query()
        .order_by(WishlistGroup::position.asc())
        .get()
        .await
        .unwrap();
    let actual_ids: Vec<_> = reordered.iter().map(|g| g.id).collect();
    assert_eq!(actual_ids, reversed_ids);
}

#[laravel::test]
async fn wishlist_item_dependencies_and_public_display(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "Deps User",
            "email": "deps@example.com",
            "password": "super-secret-password",
            "household_name": "Deps Home"
        }))
        .await
        .assert_redirect();

    let user = User::first_where(User::email.eq("deps@example.com"))
        .await
        .unwrap()
        .expect("user should exist");
    let username = user.username.clone().expect("username should be generated");
    let group = WishlistGroup::query().first().await.unwrap().expect("starter group");

    // Create prerequisite item A (private)
    app.post("/wishlist/items")
        .acting_as(&user)
        .json(json!({
            "group_id": group.id,
            "name": "LG OLED TV",
            "quantity": 1,
            "unit_price_minor": 499900,
            "currency": "PLN",
            "is_public": false
        }))
        .await
        .assert_redirect();

    let tv = WishlistItem::first_where(WishlistItem::name.eq("LG OLED TV"))
        .await
        .unwrap()
        .expect("TV item");

    // Create public item B requiring item A
    app.post("/wishlist/items")
        .acting_as(&user)
        .json(json!({
            "group_id": group.id,
            "name": "TV Wall Mount",
            "quantity": 1,
            "unit_price_minor": 29900,
            "currency": "PLN",
            "is_public": true,
            "required_item_ids": [tv.id]
        }))
        .await
        .assert_redirect();

    let mount = WishlistItem::first_where(WishlistItem::name.eq("TV Wall Mount"))
        .await
        .unwrap()
        .expect("mount item");

    // Public wishlist shows Wall Mount and mentions LG OLED TV as a requirement
    let public_res = app.get(format!("/u/{username}")).await;
    public_res.assert_ok();
    public_res.assert_see("TV Wall Mount");
    public_res.assert_see("LG OLED TV");

    // Attempting a cycle (TV requiring Wall Mount) should be ignored
    app.put(format!("/wishlist/items/{}", tv.id))
        .acting_as(&user)
        .json(json!({
            "group_id": group.id,
            "name": "LG OLED TV",
            "quantity": 1,
            "unit_price_minor": 499900,
            "currency": "PLN",
            "is_public": false,
            "required_item_ids": [mount.id]
        }))
        .await
        .assert_redirect();

    let tv_deps = app::models::WishlistItemDependency::query()
        .filter(app::models::WishlistItemDependency::item_id.eq(tv.id))
        .get()
        .await
        .unwrap();
    assert!(tv_deps.is_empty(), "circular dependency must not be saved");

    // Once TV is marked purchased, public wishlist no longer lists TV as an unpurchased prerequisite
    app.post(format!("/wishlist/items/{}/toggle", tv.id))
        .acting_as(&user)
        .json(json!({ "savings_account_id": null }))
        .await
        .assert_redirect();

    let public_after = app.get(format!("/u/{username}")).await;
    public_after.assert_ok();
    public_after.assert_see("TV Wall Mount");
    public_after.assert_dont_see("LG OLED TV");
}

#[laravel::test]
async fn owner_can_delete_extra_household_but_not_last_one(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "Owner",
            "email": "owner-del@example.com",
            "password": "super-secret-password",
            "household_name": "Primary Home"
        }))
        .await
        .assert_redirect();

    let owner = User::first_where(User::email.eq("owner-del@example.com"))
        .await
        .unwrap()
        .expect("owner should exist");

    let primary = Household::first_where(Household::name.eq("Primary Home"))
        .await
        .unwrap()
        .expect("primary household should exist");

    // 1. Owner cannot delete their only household
    app.delete(format!("/settings/households/{}", primary.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert_eq!(Household::query().count().await.unwrap(), 1);

    // 2. Invite a non-owner member to Primary Home
    app.post("/register")
        .json(json!({
            "name": "Member",
            "email": "member-del@example.com",
            "password": "super-secret-password",
            "invite_code": primary.invite_code
        }))
        .await
        .assert_redirect();

    let member = User::first_where(User::email.eq("member-del@example.com"))
        .await
        .unwrap()
        .expect("member should exist");

    // 3. Owner creates a second household
    app.post("/settings/households")
        .acting_as(&owner)
        .json(json!({
            "name": "Vacation Fund",
            "base_currency": "USD"
        }))
        .await
        .assert_redirect();

    assert_eq!(Household::query().count().await.unwrap(), 2);

    let vacation = Household::first_where(Household::name.eq("Vacation Fund"))
        .await
        .unwrap()
        .expect("second household should exist");

    // 4. Non-owner member cannot delete Primary Home
    app.delete(format!("/settings/households/{}", primary.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    // 5. Owner CAN delete the extra household and keeps working on the remaining one
    app.delete(format!("/settings/households/{}", vacation.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    assert_eq!(Household::query().count().await.unwrap(), 1);
    app.get("/dashboard").acting_as(&owner).await.assert_ok();
}

#[laravel::test]
async fn user_can_update_profile_avatar_and_password(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "Initial Name",
            "email": "profile-test@example.com",
            "password": "old-password-123",
            "household_name": "Profile Home"
        }))
        .await
        .assert_redirect();

    let user = User::first_where(User::email.eq("profile-test@example.com"))
        .await
        .unwrap()
        .expect("user should exist");

    // 1. Update name, email, and uploaded avatar image
    let sample_png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
    app.put("/settings/profile")
        .acting_as(&user)
        .json(json!({
            "name": "Updated Name",
            "email": "updated-profile@example.com",
            "avatar_url": sample_png
        }))
        .await
        .assert_redirect();

    let refreshed = User::find(user.id).await.unwrap().unwrap();
    assert_eq!(refreshed.name, "Updated Name");
    assert_eq!(refreshed.email, "updated-profile@example.com");
    assert_eq!(refreshed.avatar_url.as_deref(), Some(sample_png));

    // 2. Reject invalid / unsafe avatar payloads (SVG / script)
    app.put("/settings/profile")
        .acting_as(&refreshed)
        .json(json!({
            "name": "Updated Name",
            "email": "updated-profile@example.com",
            "avatar_url": "data:image/svg+xml;base64,PHN2Zz48L3N2Zz4="
        }))
        .await
        .assert_unprocessable();

    // 3. Reject wrong current password
    app.put("/settings/password")
        .acting_as(&refreshed)
        .json(json!({
            "current_password": "wrong-password",
            "password": "new-password-456",
            "password_confirmation": "new-password-456"
        }))
        .await
        .assert_unprocessable();

    // 4. Reject mismatched confirmation
    app.put("/settings/password")
        .acting_as(&refreshed)
        .json(json!({
            "current_password": "old-password-123",
            "password": "new-password-456",
            "password_confirmation": "different-password"
        }))
        .await
        .assert_unprocessable();

    // 5. Valid password update succeeds and new password works for login
    app.put("/settings/password")
        .acting_as(&refreshed)
        .json(json!({
            "current_password": "old-password-123",
            "password": "new-password-456",
            "password_confirmation": "new-password-456"
        }))
        .await
        .assert_redirect();

    app.post("/login")
        .json(json!({
            "email": "updated-profile@example.com",
            "password": "new-password-456"
        }))
        .await
        .assert_redirect();
}

#[laravel::test]
async fn household_defaults_to_usd_eur_and_supports_custom_currencies(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "Global User",
            "email": "global-fx@example.com",
            "password": "super-secret-password",
            "household_name": "Global Home"
        }))
        .await
        .assert_redirect();

    let user = User::first_where(User::email.eq("global-fx@example.com"))
        .await
        .unwrap()
        .expect("user should exist");

    let household = Household::first_where(Household::name.eq("Global Home"))
        .await
        .unwrap()
        .expect("household should exist");

    assert_eq!(household.base_currency, "USD");
    assert_eq!(household.display_currency, "EUR");

    // Add a custom currency (CHF) to the household
    app.post("/settings/currencies")
        .acting_as(&user)
        .json(json!({ "currency": "CHF" }))
        .await
        .assert_redirect();

    let chf_rate = app::models::ExchangeRate::query()
        .filter(
            app::models::ExchangeRate::household_id.eq(household.id)
                & app::models::ExchangeRate::base_currency.eq("CHF")
                & app::models::ExchangeRate::quote_currency.eq("USD"),
        )
        .first()
        .await
        .unwrap()
        .expect("CHF->USD exchange rate should be created");

    // Remove the custom exchange rate
    app.delete(format!("/settings/rates/{}", chf_rate.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    let remaining = app::models::ExchangeRate::query()
        .filter(app::models::ExchangeRate::id.eq(chf_rate.id))
        .first()
        .await
        .unwrap();
    assert!(remaining.is_none(), "removed exchange rate should be deleted");
}

#[laravel::test]
async fn savings_crud_adjust_and_wishlist_purchase_deduction(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "Saver",
            "email": "saver@example.com",
            "password": "super-secret-password",
            "household_name": "Savings Home"
        }))
        .await
        .assert_redirect();

    let user = User::first_where(User::email.eq("saver@example.com"))
        .await
        .unwrap()
        .expect("user should exist");

    // Create a savings account
    app.post("/savings")
        .acting_as(&user)
        .json(json!({
            "name": "Emergency Vault",
            "currency": "USD",
            "balance_minor": 100_000,
            "account_type": "bank",
            "include_in_total": true
        }))
        .await
        .assert_redirect();

    let account = app::models::SavingsAccount::first_where(app::models::SavingsAccount::name.eq("Emergency Vault"))
        .await
        .unwrap()
        .expect("savings account should exist");
    assert_eq!(account.balance_minor, 100_000);

    // Update savings account
    app.put(format!("/savings/{}", account.id))
        .acting_as(&user)
        .json(json!({
            "name": "Emergency Vault Updated",
            "currency": "USD",
            "balance_minor": 120_000,
            "account_type": "piggybank",
            "include_in_total": true
        }))
        .await
        .assert_redirect();

    // Adjust balance by +$50.00
    app.post(format!("/savings/{}/adjust", account.id))
        .acting_as(&user)
        .json(json!({ "delta_minor": 5_000 }))
        .await
        .assert_redirect();

    let after_adjust = app::models::SavingsAccount::find(account.id).await.unwrap().unwrap();
    assert_eq!(after_adjust.balance_minor, 125_000);

    // Create wishlist item ($25.00) and mark purchased deducting from this account
    let group = WishlistGroup::query().first().await.unwrap().expect("starter group");
    app.post("/wishlist/items")
        .acting_as(&user)
        .json(json!({
            "group_id": group.id,
            "name": "Desk Lamp",
            "quantity": 1,
            "unit_price_minor": 2_500,
            "currency": "USD"
        }))
        .await
        .assert_redirect();

    let item = WishlistItem::first_where(WishlistItem::name.eq("Desk Lamp"))
        .await
        .unwrap()
        .expect("item should exist");

    app.post(format!("/wishlist/items/{}/toggle", item.id))
        .acting_as(&user)
        .json(json!({ "savings_account_id": account.id }))
        .await
        .assert_redirect();

    let after_purchase = app::models::SavingsAccount::find(account.id).await.unwrap().unwrap();
    assert_eq!(after_purchase.balance_minor, 122_500);

    // Delete the savings account
    app.delete(format!("/savings/{}", account.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert!(app::models::SavingsAccount::find(account.id).await.unwrap().is_none());
}

#[laravel::test]
async fn cashflow_wishlist_and_debt_full_crud(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "Crud User",
            "email": "crud@example.com",
            "password": "super-secret-password",
            "household_name": "Crud Home"
        }))
        .await
        .assert_redirect();

    let user = User::first_where(User::email.eq("crud@example.com"))
        .await
        .unwrap()
        .expect("user should exist");

    // Cashflow create -> update -> delete
    app.post("/cashflow")
        .acting_as(&user)
        .json(json!({
            "kind": "expense",
            "name": "Internet",
            "amount_minor": 5_000,
            "currency": "USD",
            "frequency": "monthly",
            "category": "Utilities",
            "is_active": true
        }))
        .await
        .assert_redirect();

    let cf = app::models::CashflowItem::first_where(app::models::CashflowItem::name.eq("Internet"))
        .await
        .unwrap()
        .expect("cashflow item should exist");

    app.put(format!("/cashflow/{}", cf.id))
        .acting_as(&user)
        .json(json!({
            "kind": "expense",
            "name": "Fiber Internet",
            "amount_minor": 6_500,
            "currency": "USD",
            "frequency": "monthly",
            "category": "Utilities",
            "is_active": false
        }))
        .await
        .assert_redirect();

    let cf_updated = app::models::CashflowItem::find(cf.id).await.unwrap().unwrap();
    assert_eq!(cf_updated.name, "Fiber Internet");
    assert!(!cf_updated.is_active);

    app.delete(format!("/cashflow/{}", cf.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    assert!(app::models::CashflowItem::find(cf.id).await.unwrap().is_none());

    // Wishlist group create -> update -> delete
    app.post("/wishlist/groups")
        .acting_as(&user)
        .json(json!({
            "name": "Kitchen",
            "priority": "optional"
        }))
        .await
        .assert_redirect();

    let group = WishlistGroup::first_where(WishlistGroup::name.eq("Kitchen"))
        .await
        .unwrap()
        .expect("group should exist");

    app.put(format!("/wishlist/groups/{}", group.id))
        .acting_as(&user)
        .json(json!({
            "name": "Kitchen Upgrade",
            "priority": "must_have"
        }))
        .await
        .assert_redirect();

    // Wishlist item create -> toggle public -> delete
    app.post("/wishlist/items")
        .acting_as(&user)
        .json(json!({
            "group_id": group.id,
            "name": "Espresso Machine",
            "quantity": 1,
            "unit_price_minor": 49_900,
            "currency": "USD",
            "is_public": false
        }))
        .await
        .assert_redirect();

    let item = WishlistItem::first_where(WishlistItem::name.eq("Espresso Machine"))
        .await
        .unwrap()
        .expect("item should exist");
    assert!(!item.is_public);

    app.post(format!("/wishlist/items/{}/public", item.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    assert!(WishlistItem::find(item.id).await.unwrap().unwrap().is_public);

    app.delete(format!("/wishlist/items/{}", item.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    assert!(WishlistItem::find(item.id).await.unwrap().is_none());

    app.delete(format!("/wishlist/groups/{}", group.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    assert!(WishlistGroup::find(group.id).await.unwrap().is_none());

    // Update household debt
    app.patch("/household/debt")
        .acting_as(&user)
        .json(json!({ "debt_minor": 35_000 }))
        .await
        .assert_redirect();

    let household = Household::first_where(Household::name.eq("Crud Home"))
        .await
        .unwrap()
        .expect("household should exist");
    assert_eq!(household.debt_minor, 35_000);
}

#[laravel::test]
async fn owner_vs_member_settings_authorization_and_household_switch(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "House Owner",
            "email": "auth-owner@example.com",
            "password": "super-secret-password",
            "household_name": "Auth Home"
        }))
        .await
        .assert_redirect();

    let owner = User::first_where(User::email.eq("auth-owner@example.com"))
        .await
        .unwrap()
        .expect("owner should exist");
    let household = Household::first_where(Household::name.eq("Auth Home"))
        .await
        .unwrap()
        .expect("household should exist");

    app.post("/register")
        .json(json!({
            "name": "House Member",
            "email": "auth-member@example.com",
            "password": "super-secret-password",
            "invite_code": household.invite_code
        }))
        .await
        .assert_redirect();

    let member = User::first_where(User::email.eq("auth-member@example.com"))
        .await
        .unwrap()
        .expect("member should exist");

    // Non-owner member is forbidden from owner-only household settings endpoints
    app.put("/settings/household")
        .acting_as(&member)
        .json(json!({
            "name": "Hacked Home",
            "base_currency": "USD",
            "display_currency": "EUR",
            "secondary_currency": "GBP"
        }))
        .await
        .assert_forbidden();

    app.post("/settings/household/invite/regenerate")
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.post("/settings/currencies")
        .acting_as(&member)
        .json(json!({ "currency": "JPY" }))
        .await
        .assert_forbidden();

    app.post("/settings/rates")
        .acting_as(&member)
        .json(json!({
            "base_currency": "EUR",
            "quote_currency": "USD",
            "rate": "1.25",
            "is_manual": true
        }))
        .await
        .assert_forbidden();

    app.delete(format!("/settings/members/{}", owner.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    // Owner CAN pin a manual rate, regenerate invite code, and remove a member
    app.post("/settings/rates")
        .acting_as(&owner)
        .json(json!({
            "base_currency": "EUR",
            "quote_currency": "USD",
            "rate": "1.15",
            "is_manual": true
        }))
        .await
        .assert_redirect();

    let old_invite = household.invite_code.clone();
    app.post("/settings/household/invite/regenerate")
        .acting_as(&owner)
        .await
        .assert_redirect();
    let updated_household = Household::find(household.id).await.unwrap().unwrap();
    assert_ne!(updated_household.invite_code, old_invite);

    app.delete(format!("/settings/members/{}", member.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert_eq!(role(&household, &member).await, None);
    assert_eq!(role(&household, &owner).await, Some(HouseholdRole::Owner));
}

#[laravel::test]
async fn logout_and_two_factor_setup_endpoints_work(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "Sec User",
            "email": "sec@example.com",
            "password": "super-secret-password",
            "household_name": "Sec Home"
        }))
        .await
        .assert_redirect();

    let user = User::first_where(User::email.eq("sec@example.com"))
        .await
        .unwrap()
        .expect("user should exist");

    // Initiating 2FA setup succeeds and renders QR code on settings
    app.post("/settings/two-factor")
        .acting_as(&user)
        .await
        .assert_redirect();

    app.delete("/settings/two-factor")
        .acting_as(&user)
        .await
        .assert_redirect();

    // Logout redirects back to /
    app.post("/logout").acting_as(&user).await.assert_redirect();
}

#[laravel::test]
async fn security_blocks_unsafe_wishlist_urls_and_ssrf_targets(app: Application) {
    use std::net::IpAddr;

    // 1. SSRF IP classification blocks loopback, private, link-local metadata, CGNAT, and IPv6 ULA/mapped
    for blocked in [
        "127.0.0.1",
        "10.0.0.1",
        "172.16.0.1",
        "192.168.1.1",
        "169.254.169.254",
        "100.64.0.1",
        "::1",
        "fc00::1",
        "fe80::1",
        "::ffff:127.0.0.1",
        "::ffff:169.254.169.254",
    ] {
        let ip: IpAddr = blocked.parse().unwrap();
        assert!(
            !app::services::product_parser::is_safe_public_ip(ip),
            "{blocked} must be blocked"
        );
    }
    assert!(app::services::product_parser::is_safe_public_ip(
        "93.184.216.34".parse().unwrap()
    ));

    // Register user
    app.post("/register")
        .json(json!({
            "name": "Sec Tester",
            "email": "sec-url@example.com",
            "password": "super-secret-password",
            "household_name": "Sec URL Home"
        }))
        .await
        .assert_redirect();

    let user = User::first_where(User::email.eq("sec-url@example.com"))
        .await
        .unwrap()
        .expect("user should exist");
    let group = WishlistGroup::query().first().await.unwrap().expect("starter group");

    // 2. Reject javascript: XSS payloads in url and image_url
    app.post("/wishlist/items")
        .acting_as(&user)
        .json(json!({
            "group_id": group.id,
            "name": "XSS Link",
            "quantity": 1,
            "unit_price_minor": 1000,
            "currency": "USD",
            "url": "javascript:alert(1)"
        }))
        .await
        .assert_unprocessable();

    app.post("/wishlist/items")
        .acting_as(&user)
        .json(json!({
            "group_id": group.id,
            "name": "XSS Image",
            "quantity": 1,
            "unit_price_minor": 1000,
            "currency": "USD",
            "image_url": "data:image/svg+xml,<svg onload=alert(1)>"
        }))
        .await
        .assert_unprocessable();

    // 3. fetch-meta blocks cloud metadata and loopback URLs cleanly
    let res = app
        .post("/wishlist/fetch-meta")
        .acting_as(&user)
        .json(json!({ "url": "http://169.254.169.254/latest/meta-data/" }))
        .await;
    res.assert_ok();
    res.assert_see("Private or local network URLs cannot be fetched");
}

#[laravel::test]
async fn demo_reset_refuses_when_demo_mode_is_disabled(app: Application) {
    app.post("/register")
        .json(json!({
            "name": "Real Owner",
            "email": "real-owner@example.com",
            "password": "super-secret-password",
            "household_name": "Real Home"
        }))
        .await
        .assert_redirect();

    assert!(!app::services::demo::is_demo_mode());
    let ran = app::services::demo::reset_demo_database().await.unwrap();
    assert!(!ran, "demo reset must not run when DEMO_MODE is disabled");
    assert_eq!(User::query().count().await.unwrap(), 1);
}

async fn register_owner(app: &Application, name: &str, email: &str) -> User {
    app.post("/register")
        .json(json!({
            "name": name,
            "email": email,
            "password": "super-secret-password",
            "household_name": "Main Home"
        }))
        .await
        .assert_redirect();

    User::first_where(User::email.eq(email.to_lowercase()))
        .await
        .unwrap()
        .expect("user should exist")
}

#[laravel::test]
async fn email_is_case_insensitive_for_sign_in_and_registration(app: Application) {
    let user = register_owner(&app, "Case User", "Case.User@Example.com").await;
    let household = Household::query().first().await.unwrap().unwrap();
    app.post("/logout").acting_as(&user).await.assert_redirect();

    app.post("/login")
        .json(json!({ "email": "Case.User@Example.com", "password": "super-secret-password" }))
        .await
        .assert_redirect();

    app.post("/logout").acting_as(&user).await.assert_redirect();
    app.post("/register")
        .json(json!({
            "name": "Duplicate",
            "email": "CASE.user@example.com",
            "password": "super-secret-password",
            "invite_code": household.invite_code
        }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn items_cannot_be_assigned_to_or_shown_for_users_outside_the_household(app: Application) {
    let owner = register_owner(&app, "Owner", "owner@example.com").await;
    let group = WishlistGroup::query().first().await.unwrap().unwrap();

    let outsider = User::factory().create().await.unwrap();
    create_household_with_defaults(&outsider, "Other Home", "USD")
        .await
        .unwrap();
    let mut outsider = User::find(outsider.id).await.unwrap().unwrap();
    update!(outsider {
        username: Some("outsider".to_string())
    })
    .await
    .unwrap();

    let item = |assigned_to_id: Option<u64>| {
        json!({
            "group_id": group.id,
            "name": "Planted Item",
            "quantity": 1,
            "unit_price_minor": 1000,
            "currency": "USD",
            "assigned_to_id": assigned_to_id,
            "is_public": true
        })
    };

    app.post("/wishlist/items")
        .acting_as(&owner)
        .json(item(Some(outsider.id)))
        .await
        .assert_unprocessable();
    app.post("/wishlist/items")
        .acting_as(&owner)
        .json(item(Some(owner.id)))
        .await
        .assert_redirect();

    let mut saved = WishlistItem::query().first().await.unwrap().unwrap();
    app.put(format!("/wishlist/items/{}", saved.id))
        .acting_as(&owner)
        .json(item(Some(outsider.id)))
        .await
        .assert_unprocessable();

    // Rows planted before the check existed stay hidden, and their household can still edit them
    update!(saved {
        assigned_to_id: Some(outsider.id)
    })
    .await
    .unwrap();
    app.get("/u/outsider").await.assert_ok().assert_dont_see("Planted Item");
    app.put(format!("/wishlist/items/{}", saved.id))
        .acting_as(&owner)
        .json(item(Some(outsider.id)))
        .await
        .assert_redirect();
}

#[laravel::test]
async fn product_autofill_checks_every_redirect(_app: Application) {
    let http = client::fake()
        .with(
            "93.184.216.34/evil",
            client::response()
                .status(302)
                .header("location", "http://169.254.169.254/latest/meta-data/"),
        )
        .with(
            "93.184.216.34/moved",
            client::response()
                .status(301)
                .header("location", "/shop/product"),
        )
        .with(
            "93.184.216.34/shop/product",
            r#"<html><head><meta property="og:title" content="Desk Lamp"><meta property="og:image" content="lamp.jpg"></head></html>"#,
        )
        .with("93.184.216.34/loop", client::response().status(302).header("location", "/loop"))
        .prevent_stray_requests();

    let blocked = fetch_url_metadata("http://93.184.216.34/evil").await;
    assert_eq!(
        blocked.warning.as_deref(),
        Some("Private or local network URLs cannot be fetched.")
    );
    http.assert_not_sent(|request| request.url().contains("169.254.169.254"));

    let moved = fetch_url_metadata("http://93.184.216.34/moved").await;
    assert_eq!(moved.title.as_deref(), Some("Desk Lamp"));
    assert_eq!(moved.images, ["http://93.184.216.34/shop/lamp.jpg"]);

    assert!(fetch_url_metadata("http://93.184.216.34/loop").await.warning.is_some());
}

#[laravel::test]
async fn daily_rate_refresh_updates_automatic_rates_and_survives_outages(app: Application) {
    register_owner(&app, "Owner", "owner@example.com").await;
    let _http = client::fake().with(
        "open.er-api.com/*",
        client::sequence()
            .push(json!({ "rates": { "USD": 1, "EUR": 0.5, "GBP": 0.25 } }))
            .when_empty(client::failed_connection()),
    );

    for _ in ["live rates", "provider outage"] {
        refresh_all_households_rates().await.unwrap();
        let rows = ExchangeRate::all().await.unwrap();
        assert_eq!(rows.len(), 2);
        for row in rows {
            let expected = if row.base_currency == "EUR" { 2 } else { 4 };
            assert_eq!(row.rate, Decimal::from(expected), "{}", row.base_currency);
        }
    }
}

#[laravel::test]
async fn gravatar_is_served_for_household_members_only(app: Application) {
    let owner = register_owner(&app, "Owner", "Owner@Example.com").await;
    let outsider = User::factory().create().await.unwrap();
    // SHA-256 of "owner@example.com"
    let http = client::fake()
        .with(
            "gravatar.com/avatar/c8cd3c6427301eaf6665bccacd65ddb614527acc843a15463e3faba57124c351*",
            client::sequence()
                .push(client::response().header("content-type", "image/png").body("picture"))
                .push(404)
                .when_empty(client::failed_connection()),
        )
        .prevent_stray_requests();

    let url = owner.gravatar_url();
    app.get(&url).await.assert_redirect();

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("cache-control", "private, max-age=86400")
        .assert_see("picture");

    for _ in ["no Gravatar", "Gravatar unreachable"] {
        app.get(&url).acting_as(&owner).await.assert_not_found();
    }

    http.assert_sent_count(3);
    app.get(outsider.gravatar_url())
        .acting_as(&owner)
        .await
        .assert_not_found();
    http.assert_sent_count(3);
}

async fn create_account(app: &Application, user: &User, name: &str, currency: &str, balance_minor: i64) -> Uuid {
    app.post("/savings")
        .acting_as(user)
        .json(json!({
            "name": name,
            "currency": currency,
            "balance_minor": balance_minor,
            "account_type": "bank",
            "include_in_total": true
        }))
        .await
        .assert_redirect();

    SavingsAccount::first_where(SavingsAccount::name.eq(name))
        .await
        .unwrap()
        .expect("savings account should exist")
        .id
}

async fn create_item(app: &Application, user: &User, name: &str, unit_price_minor: i64) -> WishlistItem {
    let group = WishlistGroup::query().first().await.unwrap().expect("starter group");
    app.post("/wishlist/items")
        .acting_as(user)
        .json(json!({
            "group_id": group.id,
            "name": name,
            "quantity": 1,
            "unit_price_minor": unit_price_minor,
            "currency": "USD"
        }))
        .await
        .assert_redirect();

    WishlistItem::first_where(WishlistItem::name.eq(name))
        .await
        .unwrap()
        .expect("item should exist")
}

async fn toggle_purchased(app: &Application, user: &User, item: &WishlistItem, account_id: Option<Uuid>) {
    app.post(format!("/wishlist/items/{}/toggle", item.id))
        .acting_as(user)
        .json(json!({ "savings_account_id": account_id }))
        .await
        .assert_redirect();
}

async fn balance(account_id: Uuid) -> i64 {
    SavingsAccount::find(account_id).await.unwrap().unwrap().balance_minor
}

async fn status(item: &WishlistItem) -> WishlistStatus {
    WishlistItem::find(item.id).await.unwrap().unwrap().status
}

#[laravel::test]
async fn undoing_a_purchase_returns_exactly_what_was_deducted(app: Application) {
    let user = register_owner(&app, "Undo Owner", "undo@example.com").await;
    let account_id = create_account(&app, &user, "Undo Vault", "USD", 10_000).await;
    let mut item = create_item(&app, &user, "Desk Lamp", 2_500).await;

    toggle_purchased(&app, &user, &item, Some(account_id)).await;
    assert_eq!(balance(account_id).await, 7_500);

    update!(item {
        unit_price_minor: 9_900
    })
    .await
    .unwrap();
    toggle_purchased(&app, &user, &item, None).await;
    assert_eq!(
        balance(account_id).await,
        10_000,
        "a later price change must not affect the refund"
    );
    assert_eq!(status(&item).await, WishlistStatus::Planned);

    // A purchase without a deduction must not return the earlier one again.
    toggle_purchased(&app, &user, &item, None).await;
    toggle_purchased(&app, &user, &item, None).await;
    assert_eq!(balance(account_id).await, 10_000);
}

#[laravel::test]
async fn undoing_a_purchase_returns_only_what_the_account_could_cover(app: Application) {
    let user = register_owner(&app, "Short Owner", "short@example.com").await;
    let item = create_item(&app, &user, "Desk Lamp", 2_500).await;

    let short_id = create_account(&app, &user, "Nearly Empty", "USD", 1_000).await;
    toggle_purchased(&app, &user, &item, Some(short_id)).await;
    assert_eq!(balance(short_id).await, 0);
    toggle_purchased(&app, &user, &item, None).await;
    assert_eq!(balance(short_id).await, 1_000);

    let overdrawn_id = create_account(&app, &user, "Overdrawn", "USD", -500).await;
    toggle_purchased(&app, &user, &item, Some(overdrawn_id)).await;
    assert_eq!(
        balance(overdrawn_id).await,
        -500,
        "a purchase must never raise a balance"
    );
    toggle_purchased(&app, &user, &item, None).await;
    assert_eq!(balance(overdrawn_id).await, -500);
}

#[laravel::test]
async fn undoing_a_purchase_works_after_its_account_changes(app: Application) {
    let user = register_owner(&app, "Change Owner", "change@example.com").await;
    let item = create_item(&app, &user, "Desk Lamp", 2_500).await;

    let deleted_id = create_account(&app, &user, "Short Lived", "USD", 10_000).await;
    toggle_purchased(&app, &user, &item, Some(deleted_id)).await;
    app.delete(format!("/savings/{deleted_id}"))
        .acting_as(&user)
        .await
        .assert_redirect();
    toggle_purchased(&app, &user, &item, None).await;
    assert_eq!(status(&item).await, WishlistStatus::Planned);

    let household = Household::query()
        .first()
        .await
        .unwrap()
        .expect("household should exist");
    ExchangeRate::query()
        .filter(ExchangeRate::household_id.eq(household.id))
        .delete()
        .await
        .unwrap();
    create!(ExchangeRate {
        household_id: household.id,
        base_currency: "USD",
        quote_currency: "PLN",
        rate: Decimal::from(4),
        is_manual: true,
        fetched_at: laravel::now(),
    })
    .await
    .unwrap();

    let account_id = create_account(&app, &user, "Moved Abroad", "USD", 10_000).await;
    toggle_purchased(&app, &user, &item, Some(account_id)).await;
    app.put(format!("/savings/{account_id}"))
        .acting_as(&user)
        .json(json!({
            "name": "Moved Abroad",
            "currency": "PLN",
            "balance_minor": 30_000,
            "account_type": "bank",
            "include_in_total": true
        }))
        .await
        .assert_redirect();
    toggle_purchased(&app, &user, &item, None).await;
    assert_eq!(
        balance(account_id).await,
        40_000,
        "25.00 USD should return as 100.00 PLN"
    );
}

#[laravel::test]
async fn changing_the_base_currency_converts_household_debt(app: Application) {
    let owner = register_owner(&app, "Debt Owner", "debt@example.com").await;
    app.post("/settings/rates")
        .acting_as(&owner)
        .json(json!({ "base_currency": "EUR", "quote_currency": "USD", "rate": "1.25", "is_manual": true }))
        .await
        .assert_redirect();
    app.patch("/household/debt")
        .acting_as(&owner)
        .json(json!({ "debt_minor": 100_000 }))
        .await
        .assert_redirect();

    change_currencies(&app, &owner, "EUR", "USD").await.assert_redirect();
    assert_eq!(debt().await, ("EUR".to_string(), 80_000));

    change_currencies(&app, &owner, "EUR", "GBP").await.assert_redirect();
    assert_eq!(
        debt().await,
        ("EUR".to_string(), 80_000),
        "only a new base currency converts debt"
    );

    change_currencies(&app, &owner, "USD", "EUR").await.assert_redirect();
    assert_eq!(debt().await, ("USD".to_string(), 100_000));
}

#[laravel::test]
async fn changing_the_base_currency_needs_an_exchange_rate(app: Application) {
    let owner = register_owner(&app, "Rate Owner", "rate@example.com").await;
    app.patch("/household/debt")
        .acting_as(&owner)
        .json(json!({ "debt_minor": 100_000 }))
        .await
        .assert_redirect();

    change_currencies(&app, &owner, "ZZZ", "EUR")
        .await
        .assert_invalid(&["base_currency"]);
    assert_eq!(debt().await, ("USD".to_string(), 100_000));

    // A currency the household has not used yet gets a rate first.
    change_currencies(&app, &owner, "JPY", "EUR").await.assert_redirect();
    let rate = ExchangeRate::query()
        .filter(ExchangeRate::base_currency.eq("USD") & ExchangeRate::quote_currency.eq("JPY"))
        .first()
        .await
        .unwrap()
        .expect("USD to JPY rate should be saved");
    let (currency, debt_minor) = debt().await;
    assert_eq!(currency, "JPY");
    // Yen has no smaller unit, so the debt becomes a whole amount.
    assert_eq!(
        Decimal::from(debt_minor),
        (Decimal::from(100_000) * rate.rate).round(-2)
    );
}

async fn change_currencies(app: &Application, owner: &User, base: &str, display: &str) -> TestResponse {
    app.put("/settings/household")
        .acting_as(owner)
        .json(json!({
            "name": "Main Home",
            "base_currency": base,
            "display_currency": display,
            "secondary_currency": "GBP"
        }))
        .await
}

async fn debt() -> (String, i64) {
    let household = Household::query()
        .first()
        .await
        .unwrap()
        .expect("household should exist");
    (household.base_currency, household.debt_minor)
}

#[laravel::test]
async fn household_rates_win_over_built_in_rates_in_both_directions(app: Application) {
    let owner = register_owner(&app, "Pinned Owner", "pinned@example.com").await;
    app.post("/settings/rates")
        .acting_as(&owner)
        .json(json!({ "base_currency": "EUR", "quote_currency": "USD", "rate": "1.25", "is_manual": true }))
        .await
        .assert_redirect();

    let rates = build_rate_map(&ExchangeRate::all().await.unwrap());
    assert_eq!(convert_minor(8_000, "EUR", "USD", &rates), 10_000);
    assert_eq!(convert_minor(10_000, "USD", "EUR", &rates), 8_000);
}

#[laravel::test]
async fn the_timeline_plans_required_items_before_the_items_that_need_them(app: Application) {
    let owner = register_owner(&app, "Timeline Owner", "timeline@example.com").await;
    let optional = WishlistGroup::first_where(WishlistGroup::name.eq("Nice to Have"))
        .await
        .unwrap()
        .expect("starter group");

    let mount = create_item(&app, &owner, "Wall Mount", 1_000).await;
    create_item(&app, &owner, "Desk Lamp", 2_000).await;
    let mut lamp_shade = create_item(&app, &owner, "Lamp Shade", 4_000).await;
    let mut tv = create_item(&app, &owner, "TV", 8_000).await;
    let mut adapter = create_item(&app, &owner, "Power Adapter", 16_000).await;
    for item in [&mut lamp_shade, &mut tv, &mut adapter] {
        update!(item { group_id: optional.id }).await.unwrap();
    }
    require(&mount, &tv).await;
    require(&tv, &adapter).await;

    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("summary.waterfall.0.name", "Power Adapter")
        .equals("summary.waterfall.0.priority", "must_have")
        .equals("summary.waterfall.0.required_by", "TV")
        .equals("summary.waterfall.1.name", "TV")
        .equals("summary.waterfall.1.required_by", "Wall Mount")
        .equals("summary.waterfall.2.name", "Wall Mount")
        .equals("summary.waterfall.2.required_by", json!(null))
        .equals("summary.waterfall.3.name", "Desk Lamp")
        .equals("summary.waterfall.4.name", "Lamp Shade")
        .equals("summary.waterfall.4.priority", "optional")
        .has_count("summary.waterfall", 5)
        .equals("summary.must_have_minor", 27_000)
        .equals("summary.optional_minor", 4_000);

    toggle_purchased(&app, &owner, &tv, None).await;
    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("summary.waterfall.0.name", "Wall Mount")
        .equals("summary.waterfall.1.name", "Desk Lamp")
        .equals("summary.must_have_minor", 3_000)
        .equals("summary.optional_minor", 20_000);
}

async fn require(item: &WishlistItem, required: &WishlistItem) {
    create!(WishlistItemDependency {
        household_id: item.household_id,
        item_id: item.id,
        required_item_id: required.id,
    })
    .await
    .unwrap();
}

#[laravel::test]
async fn the_wishlist_and_dashboard_plan_target_dates_from_the_same_figures(app: Application) {
    let owner = register_owner(&app, "Target Owner", "target@example.com").await;
    create_account(&app, &owner, "Vault", "USD", 3_000).await;
    create_item(&app, &owner, "Desk", 10_000).await;
    let mut group = WishlistGroup::query().first().await.unwrap().expect("starter group");
    update!(group {
        target_date: Some(Date::constant(2027, 3, 1))
    })
    .await
    .unwrap();

    for page in ["/wishlist", "/dashboard"] {
        app.get(page)
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("groups.0.target_date", "2027-03-01")
            .equals("summary.total_saved_minor", 3_000)
            .equals("summary.monthly_surplus_minor", 0)
            .equals("summary.waterfall.0.group_id", json!(group.id))
            .equals("summary.waterfall.0.total_base_minor", 10_000);
    }
}

async fn invite_member(app: &Application, household: &Household, name: &str, email: &str) -> User {
    app.post("/logout").await;
    app.post("/register")
        .json(json!({
            "name": name,
            "email": email,
            "password": "super-secret-password",
            "invite_code": household.invite_code
        }))
        .await
        .assert_redirect();

    User::first_where(User::email.eq(email))
        .await
        .unwrap()
        .expect("user should exist")
}

async fn role(household: &Household, user: &User) -> Option<HouseholdRole> {
    HouseholdMember::query()
        .filter(HouseholdMember::household_id.eq(household.id) & HouseholdMember::user_id.eq(user.id))
        .first()
        .await
        .unwrap()
        .map(|membership| membership.role)
}

async fn has_activity(household: &Household, summary: &str) -> bool {
    ActivityLog::query()
        .filter(ActivityLog::household_id.eq(household.id) & ActivityLog::summary.eq(summary))
        .exists()
        .await
        .unwrap()
}

async fn leave(app: &Application, user: &User, household: &Household) -> TestResponse {
    app.delete(format!("/settings/households/{}/membership", household.id))
        .acting_as(user)
        .await
}

async fn make_owner(app: &Application, user: &User, household: &Household, new_owner: &User) -> TestResponse {
    app.put(format!("/settings/households/{}/owner", household.id))
        .acting_as(user)
        .json(json!({ "user_id": new_owner.id }))
        .await
}

#[laravel::test]
async fn members_can_leave_and_switch_to_another_household(app: Application) {
    let owner = register_owner(&app, "Leave Owner", "leave-owner@example.com").await;
    let shared = Household::query().first().await.unwrap().unwrap();
    let member = invite_member(&app, &shared, "Leaver", "leaver@example.com").await;
    let other = create_household_with_defaults(&member, "Own Place", "USD")
        .await
        .unwrap();

    leave(&app, &member, &shared).await.assert_redirect();

    assert_eq!(role(&shared, &member).await, None);
    assert_eq!(role(&shared, &owner).await, Some(HouseholdRole::Owner));
    assert!(has_activity(&shared, "Leaver left the household").await);
    app.get("/settings")
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("auth.currentHousehold.id", json!(other.id))
        .has_count("auth.households", 1);

    leave(&app, &member, &shared).await.assert_forbidden();
}

#[laravel::test]
async fn losing_the_only_household_gives_a_new_one_in_usd(app: Application) {
    let owner = register_owner(&app, "Only Owner", "only-owner@example.com").await;
    let shared = Household::query().first().await.unwrap().unwrap();
    let leaver = invite_member(&app, &shared, "Leaver", "leaver@example.com").await;
    let removed = invite_member(&app, &shared, "Removed", "removed@example.com").await;
    let newcomer = User::factory().create().await.unwrap();
    change_currencies(&app, &owner, "EUR", "USD").await.assert_redirect();
    assert_eq!(Household::find_or_fail(shared.id).await.unwrap().base_currency, "EUR");

    leave(&app, &leaver, &shared).await.assert_redirect();
    app.delete(format!("/settings/members/{}", removed.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    for user in [&leaver, &removed, &newcomer] {
        assert_eq!(role(&shared, user).await, None);
        app.get("/settings")
            .acting_as(user)
            .await
            .assert_inertia()
            .equals("isOwner", true)
            .equals("auth.currentHousehold.name", "My Household")
            .equals("auth.currentHousehold.base_currency", "USD")
            .has_count("auth.households", 1);
    }
    assert_eq!(Household::query().count().await.unwrap(), 4);
}

#[laravel::test]
async fn owners_can_hand_over_a_household_and_then_leave(app: Application) {
    let owner = register_owner(&app, "First Owner", "first-owner@example.com").await;
    let household = Household::query().first().await.unwrap().unwrap();
    let member = invite_member(&app, &household, "Second Owner", "second-owner@example.com").await;

    leave(&app, &owner, &household).await.assert_redirect();
    assert_eq!(role(&household, &owner).await, Some(HouseholdRole::Owner));

    make_owner(&app, &owner, &household, &member).await.assert_redirect();
    assert_eq!(role(&household, &owner).await, Some(HouseholdRole::Member));
    assert_eq!(role(&household, &member).await, Some(HouseholdRole::Owner));
    assert!(has_activity(&household, "Made Second Owner the household owner").await);

    leave(&app, &owner, &household).await.assert_redirect();
    assert_eq!(role(&household, &owner).await, None);
}

#[laravel::test]
async fn only_an_owner_can_choose_a_new_owner_from_the_members(app: Application) {
    let owner = register_owner(&app, "Real Owner", "real-owner@example.com").await;
    let household = Household::query().first().await.unwrap().unwrap();
    let member = invite_member(&app, &household, "Member", "member@example.com").await;
    let outsider = invite_member(&app, &household, "Outsider", "outsider@example.com").await;
    leave(&app, &outsider, &household).await.assert_redirect();

    make_owner(&app, &member, &household, &member).await.assert_forbidden();
    make_owner(&app, &outsider, &household, &outsider)
        .await
        .assert_forbidden();
    make_owner(&app, &owner, &household, &outsider).await.assert_not_found();
    make_owner(&app, &owner, &household, &owner).await.assert_not_found();

    assert_eq!(role(&household, &owner).await, Some(HouseholdRole::Owner));
    assert_eq!(role(&household, &member).await, Some(HouseholdRole::Member));
}

#[laravel::test]
async fn only_switching_changes_the_chosen_household(app: Application) {
    let user = register_owner(&app, "Switcher", "switcher@example.com").await;
    let first = Household::query().first().await.unwrap().unwrap();
    let second = create_household_with_defaults(&user, "Second Home", "USD")
        .await
        .unwrap();
    let other = User::factory().create().await.unwrap();
    let private = create_household_with_defaults(&other, "Private", "USD").await.unwrap();

    let switched = app
        .post("/settings/households/switch")
        .acting_as(&user)
        .json(json!({ "household_id": second.id }))
        .await;
    switched.assert_cookie(HOUSEHOLD_COOKIE, &second.id.to_string());

    app.get("/dashboard")
        .acting_as(&user)
        .with_cookies_from(&switched)
        .await
        .assert_cookie_missing(HOUSEHOLD_COOKIE)
        .assert_inertia()
        .equals("auth.currentHousehold.id", json!(second.id));

    for cookie in [private.id.to_string(), "not-an-id".to_string()] {
        app.get("/dashboard")
            .acting_as(&user)
            .cookie(HOUSEHOLD_COOKIE, cookie)
            .await
            .assert_inertia()
            .equals("auth.currentHousehold.id", json!(first.id));
    }

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_cookie_expired(HOUSEHOLD_COOKIE);
}

static SLOW_REQUEST_STARTED: Notify = Notify::const_new();
static SLOW_REQUEST_MAY_END: Notify = Notify::const_new();

fn app_with_a_slow_route() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/slow", async || {
                    SLOW_REQUEST_STARTED.notify_one();
                    SLOW_REQUEST_MAY_END.notified().await;
                    "done"
                });
            });
        })
        .create()
}

#[laravel::test(app = app_with_a_slow_route)]
async fn a_slow_request_does_not_undo_a_household_switch(app: Application) {
    let user = register_owner(&app, "Quick Switcher", "quick@example.com").await;
    let second = create_household_with_defaults(&user, "Second Home", "USD")
        .await
        .unwrap();
    let page = app.get("/dashboard").acting_as(&user).await;

    let (_, switched) = tokio::join!(app.get("/slow").acting_as(&user).with_cookies_from(&page), async {
        SLOW_REQUEST_STARTED.notified().await;
        let switched = app
            .post("/settings/households/switch")
            .acting_as(&user)
            .with_cookies_from(&page)
            .json(json!({ "household_id": second.id }))
            .await;
        SLOW_REQUEST_MAY_END.notify_one();
        switched
    });

    app.get("/dashboard")
        .acting_as(&user)
        .with_cookies_from(&switched)
        .await
        .assert_inertia()
        .equals("auth.currentHousehold.id", json!(second.id));
}

#[test]
fn currencies_without_a_smaller_unit_use_whole_amounts() {
    let rates = [(("USD".to_string(), "JPY".to_string()), "154.321".parse().unwrap())].into();

    assert_eq!(convert_minor(1_000, "USD", "JPY", &rates), 154_300);
    assert_eq!(convert_minor(1_000_000_000, "USD", "JPY", &rates), 154_321_000_000);
    assert_eq!(convert_minor(154_321, "JPY", "USD", &rates), 1_000);
    assert_eq!(
        convert_minor(150_050, "JPY", "JPY", &rates),
        150_050,
        "saved amounts keep their value"
    );

    assert_eq!(format_amount(150_000, "JPY"), "1500 JPY");
    assert_eq!(format_amount(-30_000, "jpy"), "-300 jpy");
    assert_eq!(format_amount(150_000, "USD"), "1500.00 USD");
    assert_eq!(format_amount(-5, "USD"), "-0.05 USD");
}

#[laravel::test]
async fn items_can_be_archived_and_restored(app: Application) {
    let owner = register_owner(&app, "Archivist", "archivist@example.com").await;
    let household = Household::query().first().await.unwrap().unwrap();
    let lamp = create_item(&app, &owner, "Lamp", 10_000).await;
    let bulb = create_item(&app, &owner, "Bulb", 500).await;
    let public_page = format!("/u/{}", owner.username.as_deref().unwrap());
    require(&lamp, &bulb).await;
    for item in [&lamp, &bulb] {
        app.post(format!("/wishlist/items/{}/public", item.id))
            .acting_as(&owner)
            .await
            .assert_redirect();
    }

    archive(&app, &owner, &bulb).await.assert_redirect();
    assert_eq!(status(&bulb).await, WishlistStatus::Archived);
    assert!(has_activity(&household, "Archived \"Bulb\"").await);

    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("summary.total_wishlist_minor", 10_000)
        .has_count("summary.waterfall", 1);
    app.get(&public_page)
        .await
        .assert_inertia()
        .has_count("items", 1)
        .equals("items.0.name", "Lamp")
        .has_count("items.0.required_items", 0);

    restore(&app, &owner, &bulb).await.assert_redirect();
    assert_eq!(status(&bulb).await, WishlistStatus::Planned);
    assert!(has_activity(&household, "Restored \"Bulb\"").await);
    app.get(&public_page).await.assert_inertia().has_count("items", 2);
}

#[laravel::test]
async fn only_planned_items_of_the_household_can_be_archived(app: Application) {
    let owner = register_owner(&app, "Item Owner", "item-owner@example.com").await;
    let account_id = create_account(&app, &owner, "Checking", "USD", 50_000).await;
    let item = create_item(&app, &owner, "Lamp", 10_000).await;
    let outsider = User::factory().create().await.unwrap();

    archive(&app, &outsider, &item).await.assert_not_found();
    restore(&app, &owner, &item).await.assert_not_found();
    assert_eq!(status(&item).await, WishlistStatus::Planned);

    toggle_purchased(&app, &owner, &item, Some(account_id)).await;
    archive(&app, &owner, &item).await.assert_not_found();
    restore(&app, &owner, &item).await.assert_not_found();
    assert_eq!(status(&item).await, WishlistStatus::Purchased);

    toggle_purchased(&app, &owner, &item, None).await;
    assert_eq!(balance(account_id).await, 50_000);
    archive(&app, &owner, &item).await.assert_redirect();
    restore(&app, &outsider, &item).await.assert_not_found();
    assert_eq!(status(&item).await, WishlistStatus::Archived);
}

async fn archive(app: &Application, user: &User, item: &WishlistItem) -> TestResponse {
    app.post(format!("/wishlist/items/{}/archive", item.id))
        .acting_as(user)
        .await
}

async fn restore(app: &Application, user: &User, item: &WishlistItem) -> TestResponse {
    app.delete(format!("/wishlist/items/{}/archive", item.id))
        .acting_as(user)
        .await
}
