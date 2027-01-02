use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{AccountType, ExchangeRate, SavingsAccount, User};
use crate::services::finance::{build_rate_map, convert_minor, record_activity};
use crate::services::household::{ChosenHousehold, resolve_current_household};

pub async fn index(Authenticated(user): Authenticated<User>, chosen: ChosenHousehold) -> laravel::Result<Page> {
    let household = resolve_current_household(&chosen, &user).await?;

    let accounts = SavingsAccount::query()
        .filter(SavingsAccount::household_id.eq(household.id))
        .order_by(SavingsAccount::created_at.asc())
        .get()
        .await?;

    let rates = ExchangeRate::query()
        .filter(ExchangeRate::household_id.eq(household.id))
        .get()
        .await?;
    let rate_map = build_rate_map(&rates);

    let mut total_base_minor = 0i64;
    let account_dtos: Vec<serde_json::Value> = accounts
        .iter()
        .map(|a| {
            let base_minor = convert_minor(a.balance_minor, &a.currency, &household.base_currency, &rate_map);
            let display_minor = convert_minor(a.balance_minor, &a.currency, &household.display_currency, &rate_map);
            if a.include_in_total {
                total_base_minor += base_minor;
            }
            json!({
                "id": a.id,
                "name": a.name,
                "currency": a.currency,
                "balance_minor": a.balance_minor,
                "account_type": a.account_type,
                "include_in_total": a.include_in_total,
                "base_minor": base_minor,
                "display_minor": display_minor,
            })
        })
        .collect();

    let total_display_minor = convert_minor(
        total_base_minor,
        &household.base_currency,
        &household.display_currency,
        &rate_map,
    );

    Ok(inertia::render(
        "Savings/Index",
        props! {
            accounts => account_dtos,
            totalBaseMinor => total_base_minor,
            totalDisplayMinor => total_display_minor,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SavingsAccountForm {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, max_length(3))]
    pub currency: String,
    pub balance_minor: i64,
    pub account_type: AccountType,
    pub include_in_total: Option<bool>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Valid(form): Valid<SavingsAccountForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;

    let acc = create!(SavingsAccount {
        household_id: household.id,
        name: form.name.trim(),
        currency: form.currency.to_uppercase(),
        balance_minor: form.balance_minor,
        account_type: form.account_type,
        include_in_total: form.include_in_total.unwrap_or(true),
    })
    .await?;

    record_activity(
        household.id,
        user.id,
        "savings.created",
        format!(
            "Created savings account \"{}\" ({:.2} {})",
            acc.name,
            acc.balance_minor as f64 / 100.0,
            acc.currency
        ),
    )
    .await;

    inertia::flash("toast", json!({ "color": "success", "title": "Account created" }))?;
    Ok(Redirect::back())
}

pub async fn update_account(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
    Valid(form): Valid<SavingsAccountForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let mut acc = SavingsAccount::query()
        .filter(SavingsAccount::id.eq(id) & SavingsAccount::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    update!(acc {
        name: form.name.trim(),
        currency: form.currency.to_uppercase(),
        balance_minor: form.balance_minor,
        account_type: form.account_type,
        include_in_total: form.include_in_total.unwrap_or(true),
    })
    .await?;

    record_activity(
        household.id,
        user.id,
        "savings.updated",
        format!(
            "Updated \"{}\" to {:.2} {}",
            acc.name,
            acc.balance_minor as f64 / 100.0,
            acc.currency
        ),
    )
    .await;

    inertia::flash("toast", json!({ "color": "success", "title": "Account updated" }))?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct AdjustBalanceForm {
    pub delta_minor: i64,
}

pub async fn adjust_balance(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
    Valid(form): Valid<AdjustBalanceForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let mut acc = SavingsAccount::query()
        .filter(SavingsAccount::id.eq(id) & SavingsAccount::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    let new_balance = acc.balance_minor.saturating_add(form.delta_minor);
    update!(acc {
        balance_minor: new_balance,
    })
    .await?;

    let sign = if form.delta_minor >= 0 { "+" } else { "" };
    record_activity(
        household.id,
        user.id,
        "savings.adjusted",
        format!(
            "Adjusted \"{}\" by {sign}{:.2} {} (now {:.2} {})",
            acc.name,
            form.delta_minor as f64 / 100.0,
            acc.currency,
            new_balance as f64 / 100.0,
            acc.currency
        ),
    )
    .await;

    inertia::flash("toast", json!({ "color": "success", "title": "Balance updated" }))?;
    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let acc = SavingsAccount::query()
        .filter(SavingsAccount::id.eq(id) & SavingsAccount::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    let name = acc.name.clone();
    acc.delete().await?;
    record_activity(
        household.id,
        user.id,
        "savings.deleted",
        format!("Deleted account \"{name}\""),
    )
    .await;
    inertia::flash("toast", json!({ "color": "neutral", "title": "Account deleted" }))?;

    Ok(Redirect::back())
}
