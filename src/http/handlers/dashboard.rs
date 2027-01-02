use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    ActivityLog, CashflowItem, ExchangeRate, SavingsAccount, User, WishlistGroup, WishlistItem, WishlistItemDependency,
};
use crate::services::finance::{build_rate_map, compute_dashboard, format_amount, record_activity};
use crate::services::household::{ChosenHousehold, resolve_current_household};

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>, chosen: ChosenHousehold) -> laravel::Result<Page> {
    let household = resolve_current_household(&chosen, &user).await?;

    let rates = ExchangeRate::query()
        .filter(ExchangeRate::household_id.eq(household.id))
        .get()
        .await?;
    let rate_map = build_rate_map(&rates);

    let savings = SavingsAccount::query()
        .filter(SavingsAccount::household_id.eq(household.id))
        .order_by(SavingsAccount::created_at.asc())
        .get()
        .await?;

    let cashflows = CashflowItem::query()
        .filter(CashflowItem::household_id.eq(household.id))
        .get()
        .await?;

    let groups = WishlistGroup::query()
        .filter(WishlistGroup::household_id.eq(household.id))
        .order_by(WishlistGroup::position.asc())
        .get()
        .await?;

    let items = WishlistItem::query()
        .filter(WishlistItem::household_id.eq(household.id))
        .order_by(WishlistItem::position.asc())
        .get()
        .await?;

    let dependencies = WishlistItemDependency::query()
        .filter(WishlistItemDependency::household_id.eq(household.id))
        .get()
        .await?;

    let recent_activity = ActivityLog::query()
        .filter(ActivityLog::household_id.eq(household.id))
        .with(ActivityLog::user)
        .order_by(ActivityLog::created_at.desc())
        .limit(12)
        .get()
        .await?;

    let activity_dtos: Vec<serde_json::Value> = recent_activity
        .iter()
        .map(|a| {
            json!({
                "id": a.id,
                "action": a.action,
                "summary": a.summary,
                "user_id": a.user_id,
                "user_name": a.user.name,
                "created_at": a.created_at,
            })
        })
        .collect();

    let summary = compute_dashboard(
        &household,
        &rate_map,
        &savings,
        &cashflows,
        &groups,
        &items,
        &dependencies,
    );

    Ok(inertia::render(
        "Dashboard",
        props! {
            summary,
            savings,
            groups,
            rates,
            recentActivity => activity_dtos,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateDebtForm {
    #[validate(min_value(0))]
    pub debt_minor: i64,
}

pub async fn update_debt(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Valid(form): Valid<UpdateDebtForm>,
) -> laravel::Result<Redirect> {
    let mut household = resolve_current_household(&chosen, &user).await?;
    let base = household.base_currency.clone();

    update!(household {
        debt_minor: form.debt_minor,
    })
    .await?;

    record_activity(
        household.id,
        user.id,
        "household.debt_updated",
        format!("Updated credit/debt to {}", format_amount(form.debt_minor, &base)),
    )
    .await;

    inertia::flash("toast", json!({ "color": "success", "title": "Debt updated" }))?;

    Ok(Redirect::back())
}
