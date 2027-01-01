use laravel::auth::{Auth, TwoFactor};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::invalid;
use serde_json::json;

use crate::http::handlers::dashboard;
use crate::models::{Household, HouseholdMember, HouseholdRole, User};
use crate::services::finance::record_activity;
use crate::services::household::{SESSION_HOUSEHOLD_KEY, create_household_with_defaults};

#[laravel::auth::page(login)]
pub async fn show_login() -> laravel::Result<Page> {
    let is_first_run = User::query().count().await? == 0;
    Ok(inertia::render("Auth/Login", props! { isFirstRun => is_first_run }))
}

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    pub remember: Option<bool>,
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<LoginForm>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember.unwrap_or(false))
        .await?;
    Ok(Redirect::intended(dashboard::index, ()))
}

#[laravel::query]
pub struct RegisterQuery {
    pub invite: Option<String>,
}

pub async fn show_register(Query(query): Query<RegisterQuery>) -> laravel::Result<Page> {
    let is_first_run = User::query().count().await? == 0;
    let invite_household = if let Some(ref code) = query.invite {
        Household::first_where(Household::invite_code.eq(code)).await?
    } else {
        None
    };

    Ok(inertia::render(
        "Auth/Register",
        props! {
            isFirstRun => is_first_run,
            inviteCode => query.invite,
            inviteHouseholdName => invite_household.map(|h| h.name),
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterForm {
    #[validate(required, max_length(120))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8))]
    pub password: Password,
    pub invite_code: Option<String>,
    pub household_name: Option<String>,
}

pub async fn register(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<RegisterForm>,
) -> laravel::Result<Redirect> {
    if crate::services::demo::is_demo_mode() {
        invalid!(email => "Registration is disabled in the public demo. Sign in with the demo account instead.");
    }

    let is_first_run = User::query().count().await? == 0;

    let invited_household = if let Some(ref code) = form.invite_code {
        let trimmed = code.trim();
        if trimmed.is_empty() {
            None
        } else {
            Household::first_where(Household::invite_code.eq(trimmed)).await?
        }
    } else {
        None
    };

    if !is_first_run && invited_household.is_none() {
        invalid!(invite_code => "Registration is invite-only on this Wishflow instance. Ask a household owner for an invite link.");
    }

    let base_slug = slugify_username(&form.name);
    let mut candidate = base_slug.clone();
    let mut suffix = 1u32;
    while User::query().filter(User::username.eq(&candidate)).exists().await? {
        suffix += 1;
        candidate = format!("{base_slug}-{suffix}");
    }

    let user = create!(User {
        name: form.name.trim(),
        username: Some(candidate),
        email: form.email.trim(),
        email_verified_at: laravel::now(),
        password: form.password,
    })
    .await?;

    let household = if let Some(h) = invited_household {
        create!(HouseholdMember {
            household_id: h.id,
            user_id: user.id,
            role: HouseholdRole::Member,
        })
        .await?;
        record_activity(
            h.id,
            user.id,
            "member.joined",
            format!("{} joined the household", user.name),
        )
        .await;
        h
    } else {
        let h_name = form
            .household_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("My Household");
        create_household_with_defaults(&user, h_name, "USD").await?
    };

    auth.login(&user).remember(true).await?;
    session.put(SESSION_HOUSEHOLD_KEY, household.id.to_string());

    inertia::flash(
        "toast",
        json!({ "color": "success", "title": "Welcome to Wishflow!", "description": format!("Signed in to {}", household.name) }),
    )?;

    Ok(redirect!(dashboard::index))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(redirect!(show_login))
}

#[laravel::auth::page(two_factor_challenge)]
pub async fn show_two_factor_challenge(two_factor: TwoFactor<User>) -> laravel::Result<Response> {
    if two_factor.challenged_user().await?.is_none() {
        return Ok(redirect!(show_login).into_response());
    }

    Ok(inertia::render("Auth/TwoFactorChallenge", props! {}).into_response())
}

#[laravel::input]
#[validate(anyone)]
pub struct TwoFactorChallengeForm {
    #[validate(required)]
    pub code: Password,
}

pub async fn two_factor_challenge(
    two_factor: TwoFactor<User>,
    Valid(form): Valid<TwoFactorChallengeForm>,
) -> laravel::Result<Redirect> {
    two_factor.challenge(&form.code).await?;
    Ok(Redirect::intended(dashboard::index, ()))
}

fn slugify_username(name: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    let trimmed = slug.trim_matches('-').to_string();
    if trimmed.len() >= 2 {
        trimmed.chars().take(32).collect()
    } else {
        format!("user-{}", laravel::str::random(6).to_ascii_lowercase())
    }
}
