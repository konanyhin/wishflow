use app::models::{Household, User, WishlistGroup};
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/").await.assert_redirect();
    app.get("/login").await.assert_ok();
    app.get("/register").await.assert_ok();
}

#[laravel::test]
async fn first_run_registration_and_invite_only_protection(app: Application) {
    // 1. First user registers openly and gets a default household
    app.post("/register")
        .json(&json!({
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
        .json(&json!({
            "name": "Intruder",
            "email": "intruder@example.com",
            "password": "super-secret-password"
        }))
        .await
        .assert_unprocessable();

    // 3. Second user WITH valid invite code joins the same household
    app.post("/register")
        .json(&json!({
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
        .json(&json!({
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

    // All core pages render cleanly
    app.get("/").acting_as(&user).await.assert_ok();
    app.get("/wishlist").acting_as(&user).await.assert_ok();
    app.get("/cashflow").acting_as(&user).await.assert_ok();
    app.get("/savings").acting_as(&user).await.assert_ok();
    app.get("/settings").acting_as(&user).await.assert_ok();

    // Add recurring income & expense
    app.post("/cashflow")
        .acting_as(&user)
        .json(&json!({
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
        .json(&json!({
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
        .json(&json!({
            "group_id": group.id,
            "name": "Shure MV7+",
            "quantity": 1,
            "unit_price_minor": 120000,
            "currency": "PLN"
        }))
        .await
        .assert_redirect();

    // Dashboard renders cleanly with populated waterfall
    app.get("/").acting_as(&user).await.assert_ok();
}
