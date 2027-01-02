use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{CashflowFrequency, CashflowItem, CashflowKind, ExchangeRate, User};
use crate::services::finance::{
    build_rate_map, convert_minor, format_amount, normalize_to_monthly_minor, record_activity,
};
use crate::services::household::{ChosenHousehold, resolve_current_household};

pub async fn index(Authenticated(user): Authenticated<User>, chosen: ChosenHousehold) -> laravel::Result<Page> {
    let household = resolve_current_household(&chosen, &user).await?;

    let items = CashflowItem::query()
        .filter(CashflowItem::household_id.eq(household.id))
        .order_by(CashflowItem::created_at.asc())
        .get()
        .await?;

    let rates = ExchangeRate::query()
        .filter(ExchangeRate::household_id.eq(household.id))
        .get()
        .await?;
    let rate_map = build_rate_map(&rates);

    let mut total_income_minor = 0i64;
    let mut total_expense_minor = 0i64;
    let mut enriched = Vec::with_capacity(items.len());

    for item in &items {
        let monthly_orig = normalize_to_monthly_minor(item.amount_minor, item.frequency);
        let monthly_base = convert_minor(monthly_orig, &item.currency, &household.base_currency, &rate_map);
        if item.is_active {
            match item.kind {
                CashflowKind::Income => total_income_minor += monthly_base,
                CashflowKind::Expense => total_expense_minor += monthly_base,
            }
        }
        enriched.push((item, monthly_base));
    }

    let dtos: Vec<serde_json::Value> = enriched
        .into_iter()
        .map(|(item, monthly_base)| {
            let pct_of_income = if total_income_minor > 0 && item.kind == CashflowKind::Expense {
                (monthly_base as f64 / total_income_minor as f64 * 1000.0).round() / 10.0
            } else {
                0.0
            };
            json!({
                "id": item.id,
                "kind": item.kind,
                "name": item.name,
                "amount_minor": item.amount_minor,
                "currency": item.currency,
                "frequency": item.frequency,
                "category": item.category,
                "is_active": item.is_active,
                "notes": item.notes,
                "monthly_base_minor": monthly_base,
                "pct_of_income": pct_of_income,
            })
        })
        .collect();

    Ok(inertia::render(
        "Cashflow/Index",
        props! {
            items => dtos,
            totalIncomeMinor => total_income_minor,
            totalExpenseMinor => total_expense_minor,
            monthlySurplusMinor => total_income_minor - total_expense_minor,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CashflowForm {
    pub kind: CashflowKind,
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(min_value(0))]
    pub amount_minor: i64,
    #[validate(required, max_length(3))]
    pub currency: String,
    pub frequency: CashflowFrequency,
    pub category: Option<String>,
    pub is_active: Option<bool>,
    pub notes: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Valid(form): Valid<CashflowForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;

    let item = create!(CashflowItem {
        household_id: household.id,
        created_by_id: user.id,
        kind: form.kind,
        name: form.name.trim(),
        amount_minor: form.amount_minor,
        currency: form.currency.to_uppercase(),
        frequency: form.frequency,
        category: form.category,
        is_active: form.is_active.unwrap_or(true),
        notes: form.notes,
    })
    .await?;

    record_activity(
        household.id,
        user.id,
        "cashflow.created",
        format!(
            "Added {} \"{}\" ({})",
            if item.kind == CashflowKind::Income {
                "income"
            } else {
                "expense"
            },
            item.name,
            format_amount(item.amount_minor, &item.currency)
        ),
    )
    .await;

    inertia::flash("toast", json!({ "color": "success", "title": "Cash flow entry saved" }))?;
    Ok(Redirect::back())
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
    Valid(form): Valid<CashflowForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let mut item = CashflowItem::query()
        .filter(CashflowItem::id.eq(id) & CashflowItem::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    update!(item {
        kind: form.kind,
        name: form.name.trim(),
        amount_minor: form.amount_minor,
        currency: form.currency.to_uppercase(),
        frequency: form.frequency,
        category: form.category,
        is_active: form.is_active.unwrap_or(true),
        notes: form.notes,
    })
    .await?;

    inertia::flash(
        "toast",
        json!({ "color": "success", "title": "Cash flow entry updated" }),
    )?;
    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let item = CashflowItem::query()
        .filter(CashflowItem::id.eq(id) & CashflowItem::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    let name = item.name.clone();
    item.delete().await?;
    record_activity(
        household.id,
        user.id,
        "cashflow.deleted",
        format!("Removed cash flow entry \"{name}\""),
    )
    .await;
    inertia::flash("toast", json!({ "color": "neutral", "title": "Entry deleted" }))?;

    Ok(Redirect::back())
}
