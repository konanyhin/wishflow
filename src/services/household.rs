use std::str::FromStr;

use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::session::Session;
use laravel::str::Uuid;

use crate::models::{
    AccountType, ExchangeRate, Household, HouseholdMember, HouseholdRole, SavingsAccount, User, WishlistGroup,
    WishlistPriority,
};
use crate::services::finance::default_rates_for_pln;

pub const SESSION_HOUSEHOLD_KEY: &str = "current_household_id";

pub fn generate_invite_code() -> String {
    laravel::str::random(12)
}

pub async fn create_household_with_defaults(
    owner: &User,
    name: &str,
    base_currency: &str,
) -> laravel::Result<Household> {
    let household = create!(Household {
        name,
        base_currency: base_currency.to_uppercase(),
        display_currency: "USD",
        secondary_currency: "UAH",
        debt_minor: 0,
        invite_code: generate_invite_code(),
    })
    .await?;

    create!(HouseholdMember {
        household_id: household.id,
        user_id: owner.id,
        role: HouseholdRole::Owner,
    })
    .await?;

    for (base, quote, val) in default_rates_for_pln() {
        if let Ok(rate) = Decimal::from_str(val) {
            let _ = create!(ExchangeRate {
                household_id: household.id,
                base_currency: base,
                quote_currency: quote,
                rate,
                is_manual: false,
                fetched_at: laravel::now(),
            })
            .await;
        }
    }

    let _ = create!(WishlistGroup {
        household_id: household.id,
        name: "Must Have",
        priority: WishlistPriority::MustHave,
        position: 0,
    })
    .await;

    let _ = create!(WishlistGroup {
        household_id: household.id,
        name: "Nice to Have",
        priority: WishlistPriority::Optional,
        position: 1,
    })
    .await;

    let _ = create!(SavingsAccount {
        household_id: household.id,
        name: format!("Main {}", household.base_currency),
        currency: household.base_currency.clone(),
        balance_minor: 0,
        account_type: AccountType::Bank,
        include_in_total: true,
    })
    .await;

    Ok(household)
}

pub async fn user_households(user: &User) -> laravel::Result<Vec<Household>> {
    let memberships = HouseholdMember::query()
        .filter(HouseholdMember::user_id.eq(user.id))
        .get()
        .await?;

    let ids: Vec<Uuid> = memberships.iter().map(|m| m.household_id).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    Household::query()
        .filter(Household::id.is_in(ids))
        .order_by(Household::created_at.asc())
        .get()
        .await
}

pub async fn resolve_current_household(session: &Session, user: &User) -> laravel::Result<Household> {
    let households = user_households(user).await?;

    if let Some(raw_id) = session.get::<String>(SESSION_HOUSEHOLD_KEY)
        && let Ok(parsed) = Uuid::parse_str(&raw_id)
        && let Some(found) = households.iter().find(|h| h.id == parsed)
    {
        return Ok(found.clone());
    }

    if let Some(first) = households.into_iter().next() {
        session.put(SESSION_HOUSEHOLD_KEY, first.id.to_string());
        return Ok(first);
    }

    let created = create_household_with_defaults(user, "My Household", "PLN").await?;
    session.put(SESSION_HOUSEHOLD_KEY, created.id.to_string());
    Ok(created)
}
