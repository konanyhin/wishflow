use app::models::{Household, HouseholdMember, HouseholdRole, User};
use app::services::household::create_household_with_defaults;
use app::services::password_reset::create_reset_link;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn sign_in(app: &Application, email: &str, password: &str) -> laravel::testing::TestResponse {
    app.post("/login")
        .json(json!({ "email": email, "password": password }))
        .await
}

async fn reset(app: &Application, link: &str) -> laravel::testing::TestResponse {
    app.post(link)
        .json(json!({ "password": "a-new-password", "password_confirmation": "a-new-password" }))
        .await
}

#[laravel::test]
async fn a_reset_link_changes_the_password_once_and_ends_sessions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let session = sign_in(&app, &user.email, "password").await;
    app.get("/settings").with_cookies_from(&session).await.assert_ok();

    let link = create_reset_link(&user).await?;
    app.get(&link).await.assert_ok().assert_see(&user.email);
    reset(&app, &link).await.assert_redirect_to("/login");

    app.get("/settings")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");
    sign_in(&app, &user.email, "password").await.assert_unprocessable();
    sign_in(&app, &user.email, "a-new-password").await.assert_redirect();

    reset(&app, &link).await.assert_unprocessable();
    app.get(&link).await.assert_ok().assert_dont_see(&user.email);
    Ok(())
}

#[laravel::test]
async fn old_and_mismatched_links_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    let replaced = create_reset_link(&user).await?;
    let current = create_reset_link(&user).await?;
    let for_other_user = current.replace(
        &format!("/reset-password/{}/", user.id),
        &format!("/reset-password/{}/", other.id),
    );
    reset(&app, &replaced).await.assert_unprocessable();
    reset(&app, &for_other_user).await.assert_unprocessable();

    app.travel(25.hours());
    reset(&app, &current).await.assert_unprocessable();
    Ok(())
}

#[laravel::test]
async fn the_server_command_prints_a_reset_link(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command_args(["user:reset-link", &user.email.to_uppercase()])
        .await
        .assert_successful()
        .assert_output_contains(&format!("/reset-password/{}/", user.id));
    app.command("user:reset-link nobody@example.com").await.assert_failed();
    Ok(())
}

async fn add_member(household: &Household) -> laravel::Result<User> {
    let member = User::factory().create().await?;
    create!(HouseholdMember {
        household_id: household.id,
        user_id: member.id,
        role: HouseholdRole::Member,
    })
    .await?;
    Ok(member)
}

#[laravel::test]
async fn only_owners_can_create_links_and_only_for_their_members(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let household = create_household_with_defaults(&owner, "Home", "USD").await?;
    let member = add_member(&household).await?;
    let other_member = add_member(&household).await?;
    let stranger = User::factory().create().await?;
    let url = |user: &User| format!("/settings/members/{}/reset-link", user.id);

    app.post(url(&other_member)).acting_as(&member).await.assert_forbidden();
    app.post(url(&stranger)).acting_as(&owner).await.assert_not_found();
    app.post(url(&owner)).acting_as(&owner).await.assert_not_found();
    app.post(url(&member)).await.assert_redirect_to("/login");

    let created = app.post(url(&member)).acting_as(&owner).await;
    created.assert_redirect();
    app.get("/settings")
        .acting_as(&owner)
        .with_cookies_from(&created)
        .await
        .assert_see(&format!(r"\/reset-password\/{}\/", member.id));
    app.get("/dashboard")
        .acting_as(&member)
        .await
        .assert_see(&format!("Created a password reset link for {}", member.name));
    Ok(())
}
