use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::auth;
use crate::services::password_reset::{find_user_by_link, reset_with_link};

pub async fn show_forgot_password() -> Page {
    inertia::render("Auth/ForgotPassword", props! {})
}

pub async fn show_reset_password(Params((user_id, token)): Params<(u64, String)>) -> laravel::Result<Page> {
    let user = find_user_by_link(user_id, &token).await?;

    Ok(inertia::render(
        "Auth/ResetPassword",
        props! { email => user.map(|u| u.email) },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPasswordForm {
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
}

pub async fn reset_password(
    Params((user_id, token)): Params<(u64, String)>,
    Valid(form): Valid<ResetPasswordForm>,
) -> laravel::Result<Redirect> {
    if !reset_with_link(user_id, &token, &form.password).await? {
        invalid!(password => "This link no longer works. Ask for a new one.");
    }

    inertia::flash("status", "Your password has been changed. Sign in with the new one.")?;
    Ok(redirect!(auth::show_login))
}
