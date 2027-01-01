use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::json;

fn app_with_email() -> Application {
    app::testing::configure()
        .with_envs([("MAIL_MAILER", "resend"), ("RESEND_API_KEY", "test")])
        .create()
}

async fn sign_in(app: &Application, email: &str, password: &str) -> laravel::testing::TestResponse {
    app.post("/login")
        .json(json!({ "email": email, "password": password }))
        .await
}

#[laravel::test(app = app_with_email)]
async fn a_reset_link_changes_the_password_once(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .json(json!({ "email": user.email.to_uppercase() }))
        .await
        .assert_redirect();
    mail.assert_sent_to::<ResetPasswordEmail>(&user);
    let emails = mail.sent::<ResetPasswordEmail>();
    let link = emails[0].mailable();
    app.get(&link.url).await.assert_ok().assert_see(r#""isValid":true"#);

    let reset = json!({
        "token": link.token,
        "email": user.email,
        "password": "a-new-password",
        "password_confirmation": "a-new-password",
    });
    app.post("/reset-password")
        .json(reset.clone())
        .await
        .assert_redirect_to("/login");
    app.post("/reset-password").json(reset).await.assert_unprocessable();

    sign_in(&app, &user.email, "password").await.assert_unprocessable();
    sign_in(&app, &user.email, "a-new-password").await.assert_redirect();
    Ok(())
}

#[laravel::test(app = app_with_email)]
async fn forgot_password_does_not_reveal_unknown_emails(app: Application) {
    let mail = mail::fake();
    app.post("/forgot-password")
        .json(json!({ "email": "nobody@example.com" }))
        .await
        .assert_redirect();
    mail.assert_not_sent::<ResetPasswordEmail>();
}

#[laravel::test]
async fn reset_links_are_unavailable_without_a_mailer(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.get("/forgot-password")
        .await
        .assert_ok()
        .assert_see(r#""canEmail":false"#);
    app.post("/forgot-password")
        .json(json!({ "email": user.email }))
        .await
        .assert_not_found();
    mail.assert_not_sent::<ResetPasswordEmail>();
    Ok(())
}

#[laravel::test]
async fn the_server_command_sets_a_temporary_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let session = sign_in(&app, &user.email, "password").await;
    app.get("/settings").with_cookies_from(&session).await.assert_ok();

    app.command_args(["user:reset-password", &user.email.to_uppercase()])
        .await
        .assert_successful()
        .assert_output_contains("Temporary password for");
    app.get("/settings")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");
    sign_in(&app, &user.email, "password").await.assert_unprocessable();

    app.command("user:reset-password nobody@example.com")
        .await
        .assert_failed();
    Ok(())
}
