use laravel::auth::{Passwords, ResetPasswordEmail};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::prelude::*;

use crate::http::handlers::auth;
use crate::models::User;
use crate::services::demo::is_demo_mode;

/// Emails only leave the server once the owner picks a real mailer.
fn can_email_reset_links() -> bool {
    !is_demo_mode() && laravel::config().mail.default != "log"
}

pub async fn show_forgot_password() -> Page {
    inertia::render("Auth/ForgotPassword", props! { canEmail => can_email_reset_links() })
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPasswordForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

pub async fn send_reset_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPasswordForm>,
) -> laravel::Result<Redirect> {
    if !can_email_reset_links() {
        return Err(laravel::abort(404));
    }

    passwords
        .send_reset_link_with(&form.email, async |user, token| {
            let url = route!(show_reset_password, token = &token, email = &form.email)?;
            // Self-hosted installs run no queue worker.
            mail::to(&user).send_background(ResetPasswordEmail { url, token })
        })
        .await?;

    inertia::flash("status", "If that email has an account, a reset link is on its way.")?;
    Ok(Redirect::back())
}

#[laravel::query]
pub struct ResetLinkQuery {
    #[default]
    pub email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn show_reset_password(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(query): Query<ResetLinkQuery>,
) -> laravel::Result<Page> {
    let is_valid = passwords.validate(&query.email, &token).await?.is_some();

    Ok(inertia::render(
        "Auth/ResetPassword",
        props! { token => token, email => query.email, isValid => is_valid },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPasswordForm {
    #[validate(required)]
    pub token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
}

pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPasswordForm>,
) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    inertia::flash("status", "Your password has been changed. Sign in with the new one.")?;
    Ok(redirect!(auth::show_login))
}
