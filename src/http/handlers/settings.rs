use std::collections::HashMap;
use std::str::FromStr;

use laravel::auth::{Authenticated, TwoFactor};
use laravel::db;
use laravel::hash::{self, Password};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{ExchangeRate, Household, HouseholdMember, HouseholdPolicy, HouseholdRole, User};
use crate::services::finance::{
    build_rate_map, convert_minor, get_cached_usd_rates, lookup_pair_rate, record_activity, refresh_household_rates,
};
use crate::services::household::{
    SESSION_HOUSEHOLD_KEY, create_household_with_defaults, find_membership, first_or_new_household,
    generate_invite_code, lock_household, resolve_current_household,
};
use crate::services::password_reset::create_reset_link;

pub async fn index(
    Authenticated(user): Authenticated<User>,
    two_factor: TwoFactor<User>,
    session: Session,
) -> laravel::Result<Page> {
    let household = resolve_current_household(&session, &user).await?;

    let rates = ExchangeRate::query()
        .filter(ExchangeRate::household_id.eq(household.id))
        .order_by(ExchangeRate::base_currency.asc())
        .get()
        .await?;

    let is_owner = user.can(HouseholdPolicy::manage, &household).await?;

    let pending_2fa = match two_factor.pending()? {
        Some(setup) => Some(json!({
            "qrCode": setup.qr_code_svg()?,
            "key": setup.secret(),
        })),
        None => None,
    };

    let recovery_codes = user.two_factor.as_ref().map(|c| c.recovery_codes());

    Ok(inertia::render(
        "Settings/Index",
        props! {
            rates,
            isOwner => is_owner,
            pendingTwoFactor => pending_2fa,
            recoveryCodes => recovery_codes,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateHouseholdForm {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, max_length(3))]
    pub base_currency: String,
    #[validate(required, max_length(3))]
    pub display_currency: String,
    #[validate(required, max_length(3))]
    pub secondary_currency: String,
}

pub async fn update_household(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<UpdateHouseholdForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&session, &user).await?;
    user.authorize(HouseholdPolicy::manage, &household).await?;

    let base = form.base_currency.trim().to_ascii_uppercase();
    let display = form.display_currency.trim().to_ascii_uppercase();
    let secondary = form.secondary_currency.trim().to_ascii_uppercase();
    let usd_rates = get_cached_usd_rates().await;

    let debt_change = db::transaction(async |_| {
        let mut household = Household::query()
            .filter(Household::id.eq(household.id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let old_base = household.base_currency.clone();
        let old_debt_minor = household.debt_minor;

        if !ensure_rate(household.id, &old_base, &base, &usd_rates).await? {
            invalid!(base_currency => format!("There is no exchange rate from {old_base} to {base}. Add one first."));
        }
        for quote in [&display, &secondary] {
            ensure_rate(household.id, quote, &base, &usd_rates).await?;
        }

        let rates = ExchangeRate::query()
            .filter(ExchangeRate::household_id.eq(household.id))
            .get()
            .await?;
        let debt_minor = convert_minor(old_debt_minor, &old_base, &base, &build_rate_map(&rates));

        update!(household {
            name: form.name.trim(),
            base_currency: base.clone(),
            display_currency: display.clone(),
            secondary_currency: secondary.clone(),
            debt_minor,
        })
        .await?;

        Ok((old_base != base && old_debt_minor != 0).then(|| {
            format!(
                "{:.2} {old_base} to {:.2} {base}",
                old_debt_minor as f64 / 100.0,
                debt_minor as f64 / 100.0
            )
        }))
    })
    .await?;

    if let Some(change) = &debt_change {
        record_activity(
            household.id,
            user.id,
            "household.debt_updated",
            format!("Converted credit/debt from {change}"),
        )
        .await;
    }

    inertia::flash(
        "toast",
        json!({
            "color": "success",
            "title": "Household updated",
            "description": debt_change.map(|change| format!("Debt converted from {change}")),
        }),
    )?;
    Ok(Redirect::back())
}

/// Saves the pair in the direction with the larger number, since rates keep only six decimals.
/// Returns whether the household has a rate for the pair.
async fn ensure_rate(
    household_id: Uuid,
    from: &str,
    to: &str,
    usd_rates: &HashMap<String, Decimal>,
) -> laravel::Result<bool> {
    if from == to {
        return Ok(true);
    }

    let exists = ExchangeRate::query()
        .filter(
            ExchangeRate::household_id.eq(household_id)
                & ((ExchangeRate::base_currency.eq(from) & ExchangeRate::quote_currency.eq(to))
                    | (ExchangeRate::base_currency.eq(to) & ExchangeRate::quote_currency.eq(from))),
        )
        .exists()
        .await?;
    if exists {
        return Ok(true);
    }

    let (Some(direct), Some(inverse)) = (
        lookup_pair_rate(from, to, usd_rates),
        lookup_pair_rate(to, from, usd_rates),
    ) else {
        return Ok(false);
    };
    let (base, quote, rate) = if direct >= inverse {
        (from, to, direct)
    } else {
        (to, from, inverse)
    };
    create!(ExchangeRate {
        household_id,
        base_currency: base,
        quote_currency: quote,
        rate,
        is_manual: false,
        fetched_at: laravel::now(),
    })
    .await?;

    Ok(true)
}

pub async fn regenerate_invite(
    Authenticated(user): Authenticated<User>,
    session: Session,
) -> laravel::Result<Redirect> {
    let mut household = resolve_current_household(&session, &user).await?;
    user.authorize(HouseholdPolicy::manage, &household).await?;

    update!(household {
        invite_code: generate_invite_code(),
    })
    .await?;

    inertia::flash(
        "toast",
        json!({ "color": "success", "title": "Invite link regenerated" }),
    )?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateHouseholdForm {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, max_length(3))]
    pub base_currency: String,
}

pub async fn create_household(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<CreateHouseholdForm>,
) -> laravel::Result<Redirect> {
    let household = create_household_with_defaults(&user, form.name.trim(), &form.base_currency).await?;
    session.put(SESSION_HOUSEHOLD_KEY, household.id.to_string());
    inertia::flash("toast", json!({ "color": "success", "title": "Household created" }))?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct SwitchHouseholdForm {
    pub household_id: Uuid,
}

pub async fn switch_household(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<SwitchHouseholdForm>,
) -> laravel::Result<Redirect> {
    let household = Household::find_or_fail(form.household_id).await?;
    user.authorize(HouseholdPolicy::view, &household).await?;

    session.put(SESSION_HOUSEHOLD_KEY, household.id.to_string());
    inertia::flash(
        "toast",
        json!({ "color": "success", "title": format!("Switched to {}", household.name) }),
    )?;
    Ok(Redirect::back())
}

pub async fn destroy_household(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(household_id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let household = Household::find_or_fail(household_id).await?;
    user.authorize(HouseholdPolicy::manage, &household).await?;

    let memberships = HouseholdMember::query()
        .filter(HouseholdMember::user_id.eq(user.id))
        .order_by(HouseholdMember::created_at.asc())
        .get()
        .await?;

    if memberships.len() <= 1 {
        inertia::flash(
            "toast",
            json!({
                "color": "error",
                "title": "Cannot delete your only household",
                "description": "You must keep at least one household."
            }),
        )?;
        return Ok(Redirect::back());
    }

    let next_household_id = memberships
        .iter()
        .find(|m| m.household_id != household.id)
        .map(|m| m.household_id);

    let deleted_name = household.name.clone();
    household.delete().await?;

    if let Some(next_id) = next_household_id {
        session.put(SESSION_HOUSEHOLD_KEY, next_id.to_string());
    }

    inertia::flash(
        "toast",
        json!({ "color": "neutral", "title": format!("Deleted household \"{deleted_name}\"") }),
    )?;
    Ok(Redirect::back())
}

pub async fn remove_member(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(member_user_id): Params<u64>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&session, &user).await?;
    user.authorize(HouseholdPolicy::manage, &household).await?;

    if member_user_id == user.id {
        inertia::flash(
            "toast",
            json!({ "color": "error", "title": "You cannot remove yourself" }),
        )?;
        return Ok(Redirect::back());
    }

    let removed = db::transaction(async |_| {
        let household = lock_household(household.id).await?;
        user.authorize(HouseholdPolicy::manage, &household).await?;
        let Some(membership) = find_membership(household.id, member_user_id).await? else {
            return Ok(None);
        };
        let member = membership.user.clone();
        membership.delete().await?;
        Ok(Some(member))
    })
    .await?;

    if let Some(member) = removed {
        first_or_new_household(&member, &household.base_currency).await?;
        record_activity(household.id, user.id, "member.removed", "Removed a household member").await;
        inertia::flash("toast", json!({ "color": "neutral", "title": "Member removed" }))?;
    }

    Ok(Redirect::back())
}

pub async fn leave_household(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(household_id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let household = Household::find_or_fail(household_id).await?;
    user.authorize(HouseholdPolicy::view, &household).await?;

    let has_left = db::transaction(async |_| {
        lock_household(household.id).await?;
        match find_membership(household.id, user.id).await? {
            Some(membership) if membership.role == HouseholdRole::Member => {
                membership.delete().await?;
                Ok(true)
            }
            _ => Ok(false),
        }
    })
    .await?;

    if !has_left {
        inertia::flash(
            "toast",
            json!({
                "color": "error",
                "title": "Owners cannot leave their household",
                "description": "Make another member the owner first."
            }),
        )?;
        return Ok(Redirect::back());
    }

    record_activity(
        household.id,
        user.id,
        "member.left",
        format!("{} left the household", user.name),
    )
    .await;

    let next = first_or_new_household(&user, &household.base_currency).await?;
    session.put(SESSION_HOUSEHOLD_KEY, next.id.to_string());

    inertia::flash(
        "toast",
        json!({
            "color": "neutral",
            "title": format!("You left {}", household.name),
            "description": format!("You are now in {}.", next.name),
        }),
    )?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct TransferOwnershipForm {
    pub user_id: u64,
}

pub async fn transfer_ownership(
    Authenticated(user): Authenticated<User>,
    Params(household_id): Params<Uuid>,
    Valid(form): Valid<TransferOwnershipForm>,
) -> laravel::Result<Redirect> {
    let new_owner = db::transaction(async |_| {
        let household = lock_household(household_id).await?;
        user.authorize(HouseholdPolicy::manage, &household).await?;

        let (Some(mut current), Some(mut next)) = (
            find_membership(household.id, user.id).await?,
            find_membership(household.id, form.user_id).await?,
        ) else {
            return Err(laravel::abort(404));
        };
        if next.role == HouseholdRole::Owner {
            return Err(laravel::abort(404));
        }

        update!(current {
            role: HouseholdRole::Member
        })
        .await?;
        update!(next {
            role: HouseholdRole::Owner
        })
        .await?;
        Ok(next.user.clone())
    })
    .await?;

    record_activity(
        household_id,
        user.id,
        "household.owner_changed",
        format!("Made {} the household owner", new_owner.name),
    )
    .await;

    inertia::flash(
        "toast",
        json!({ "color": "success", "title": format!("{} is now the owner", new_owner.name) }),
    )?;
    Ok(Redirect::back())
}

pub async fn create_member_reset_link(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(member_user_id): Params<u64>,
) -> laravel::Result<Redirect> {
    if crate::services::demo::is_demo_mode() {
        return demo_blocked_toast("Password resets are disabled in demo mode");
    }

    let household = resolve_current_household(&session, &user).await?;
    user.authorize(HouseholdPolicy::manage, &household).await?;

    let Some(membership) = HouseholdMember::query()
        .filter(
            HouseholdMember::household_id.eq(household.id)
                & HouseholdMember::user_id.eq(member_user_id)
                & HouseholdMember::role.eq(HouseholdRole::Member),
        )
        .with(HouseholdMember::user)
        .first()
        .await?
    else {
        return Err(laravel::abort(404));
    };

    let link = create_reset_link(&membership.user).await?;
    record_activity(
        household.id,
        user.id,
        "member.reset_link",
        format!("Created a password reset link for {}", membership.user.name),
    )
    .await;

    inertia::flash("resetLink", link)?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpsertRateForm {
    #[validate(required, max_length(3))]
    pub base_currency: String,
    #[validate(required, max_length(3))]
    pub quote_currency: String,
    #[validate(required)]
    pub rate: String,
    pub is_manual: Option<bool>,
}

pub async fn upsert_rate(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<UpsertRateForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&session, &user).await?;
    user.authorize(HouseholdPolicy::manage, &household).await?;
    let Ok(parsed_rate) = Decimal::from_str(form.rate.trim()) else {
        invalid!(rate => "Enter a valid positive number");
    };

    if parsed_rate <= Decimal::from(0) {
        invalid!(rate => "Rate must be greater than zero");
    }

    let base = form.base_currency.to_uppercase();
    let quote = form.quote_currency.to_uppercase();
    let is_manual = form.is_manual.unwrap_or(true);

    if let Some(mut existing) = ExchangeRate::query()
        .filter(
            ExchangeRate::household_id.eq(household.id)
                & ExchangeRate::base_currency.eq(&base)
                & ExchangeRate::quote_currency.eq(&quote),
        )
        .first()
        .await?
    {
        update!(existing {
            rate: parsed_rate,
            is_manual,
            fetched_at: laravel::now(),
        })
        .await?;
    } else {
        create!(ExchangeRate {
            household_id: household.id,
            base_currency: base,
            quote_currency: quote,
            rate: parsed_rate,
            is_manual,
            fetched_at: laravel::now(),
        })
        .await?;
    }

    inertia::flash("toast", json!({ "color": "success", "title": "Exchange rate saved" }))?;
    Ok(Redirect::back())
}

pub async fn refresh_rates(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&session, &user).await?;
    let count = refresh_household_rates(household.id).await?;

    let (color, title) = if count > 0 {
        ("success", format!("Updated {count} exchange rates"))
    } else {
        (
            "warning",
            "No rates updated. The rates service may be offline, or all rates are set by hand.".to_string(),
        )
    };

    inertia::flash("toast", json!({ "color": color, "title": title }))?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddCurrencyForm {
    #[validate(required, min_length(3), max_length(3))]
    pub currency: String,
}

pub async fn add_currency(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<AddCurrencyForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&session, &user).await?;
    user.authorize(HouseholdPolicy::manage, &household).await?;

    let code = form.currency.trim().to_ascii_uppercase();
    if code.len() != 3 || !code.chars().all(|c| c.is_ascii_alphabetic()) {
        invalid!(currency => "Enter a valid 3-letter ISO currency code.");
    }

    if code == household.base_currency {
        inertia::flash(
            "toast",
            json!({ "color": "neutral", "title": format!("{code} is already your base currency") }),
        )?;
        return Ok(Redirect::back());
    }

    let exists = ExchangeRate::query()
        .filter(
            ExchangeRate::household_id.eq(household.id)
                & ((ExchangeRate::base_currency.eq(&code) & ExchangeRate::quote_currency.eq(&household.base_currency))
                    | (ExchangeRate::base_currency.eq(&household.base_currency)
                        & ExchangeRate::quote_currency.eq(&code))),
        )
        .exists()
        .await?;

    if exists {
        inertia::flash(
            "toast",
            json!({ "color": "neutral", "title": format!("{code} is already in this household") }),
        )?;
        return Ok(Redirect::back());
    }

    let usd_rates = get_cached_usd_rates().await;
    let Some(rate) = lookup_pair_rate(&code, &household.base_currency, &usd_rates) else {
        invalid!(currency => "Unsupported currency code.");
    };

    create!(ExchangeRate {
        household_id: household.id,
        base_currency: code.clone(),
        quote_currency: household.base_currency.clone(),
        rate,
        is_manual: false,
        fetched_at: laravel::now(),
    })
    .await?;

    inertia::flash(
        "toast",
        json!({ "color": "success", "title": format!("Added {code} to household") }),
    )?;
    Ok(Redirect::back())
}

pub async fn destroy_rate(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(rate_id): Params<u64>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&session, &user).await?;
    user.authorize(HouseholdPolicy::manage, &household).await?;

    if let Some(rate) = ExchangeRate::query()
        .filter(ExchangeRate::id.eq(rate_id) & ExchangeRate::household_id.eq(household.id))
        .first()
        .await?
    {
        rate.delete().await?;
        inertia::flash("toast", json!({ "color": "neutral", "title": "Exchange rate removed" }))?;
    }

    Ok(Redirect::back())
}

fn demo_blocked_toast(title: &str) -> laravel::Result<Redirect> {
    inertia::flash(
        "toast",
        json!({
            "color": "warning",
            "title": title,
            "description": "Account credentials, avatars, and 2FA are locked in the public demo."
        }),
    )?;
    Ok(Redirect::back())
}

pub async fn enable_two_factor(two_factor: TwoFactor<User>) -> laravel::Result<Redirect> {
    if crate::services::demo::is_demo_mode() {
        return demo_blocked_toast("Two-factor setup is disabled in demo mode");
    }
    two_factor.enable().await?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactorForm {
    #[validate(required)]
    pub code: Password,
}

pub async fn confirm_two_factor(
    two_factor: TwoFactor<User>,
    Valid(form): Valid<ConfirmTwoFactorForm>,
) -> laravel::Result<Redirect> {
    if crate::services::demo::is_demo_mode() {
        return demo_blocked_toast("Two-factor setup is disabled in demo mode");
    }
    two_factor.confirm(&form.code).await?;
    inertia::flash(
        "toast",
        json!({ "color": "success", "title": "Two-factor authentication enabled" }),
    )?;
    Ok(Redirect::back())
}

pub async fn disable_two_factor(two_factor: TwoFactor<User>) -> laravel::Result<Redirect> {
    two_factor.disable().await?;
    inertia::flash(
        "toast",
        json!({ "color": "neutral", "title": "Two-factor authentication disabled" }),
    )?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePublicProfileForm {
    #[validate(required, min_length(2), max_length(40))]
    pub username: String,
}

pub async fn update_public_profile(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdatePublicProfileForm>,
) -> laravel::Result<Redirect> {
    if crate::services::demo::is_demo_mode() {
        return demo_blocked_toast("Changing the public wishlist URL is disabled in demo mode");
    }

    let normalized = form.username.trim().to_ascii_lowercase();
    let valid_chars = normalized
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !normalized.starts_with('-')
        && !normalized.ends_with('-');

    if !valid_chars || normalized.len() < 2 {
        invalid!(username => "Use 2-40 lowercase letters, numbers, or hyphens (no leading/trailing hyphen).");
    }

    let taken = User::query()
        .filter(User::username.eq(&normalized) & User::id.ne(user.id))
        .exists()
        .await?;
    if taken {
        invalid!(username => "This public wishlist URL is already taken.");
    }

    update!(user {
        username: Some(normalized),
    })
    .await?;

    inertia::flash(
        "toast",
        json!({ "color": "success", "title": "Public wishlist URL updated" }),
    )?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfileForm {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    pub avatar_url: Option<String>,
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfileForm>,
) -> laravel::Result<Redirect> {
    if crate::services::demo::is_demo_mode() {
        return demo_blocked_toast("Editing profile details is disabled in demo mode");
    }

    let trimmed_name = form.name.trim().to_string();
    if trimmed_name.is_empty() {
        invalid!(name => "Please enter your name.");
    }

    let normalized_email = form.email.trim().to_lowercase();
    let email_taken = User::query()
        .filter(User::email.eq(&normalized_email) & User::id.ne(user.id))
        .exists()
        .await?;
    if email_taken {
        invalid!(email => "This email address is already in use.");
    }

    let avatar_url = match form.avatar_url.as_deref().map(str::trim) {
        Some("") | None => None,
        Some(value) => {
            let allowed_prefixes = [
                "data:image/png;base64,",
                "data:image/jpeg;base64,",
                "data:image/webp;base64,",
                "data:image/gif;base64,",
            ];
            if !allowed_prefixes.iter().any(|prefix| value.starts_with(prefix)) {
                invalid!(avatar_url => "Please upload a valid PNG, JPEG, WebP, or GIF image.");
            }
            if value.len() > 250_000 {
                invalid!(avatar_url => "Uploaded avatar image is too large.");
            }
            Some(value.to_string())
        }
    };

    update!(user {
        name: trimmed_name,
        email: normalized_email,
        avatar_url,
    })
    .await?;

    inertia::flash("toast", json!({ "color": "success", "title": "Profile updated" }))?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePasswordForm {
    #[validate(required)]
    pub current_password: Password,
    #[validate(required, min_length(8))]
    pub password: Password,
    #[validate(required)]
    pub password_confirmation: Password,
}

pub async fn update_password(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdatePasswordForm>,
) -> laravel::Result<Redirect> {
    if crate::services::demo::is_demo_mode() {
        return demo_blocked_toast("Changing passwords is disabled in demo mode");
    }

    if !hash::check(&form.current_password, &user.password).await {
        invalid!(current_password => "The current password is incorrect.");
    }

    if form.password.as_str() != form.password_confirmation.as_str() {
        invalid!(password_confirmation => "The new password confirmation does not match.");
    }

    update!(user {
        password: &form.password,
    })
    .await?;

    inertia::flash("toast", json!({ "color": "success", "title": "Password updated" }))?;
    Ok(Redirect::back())
}
