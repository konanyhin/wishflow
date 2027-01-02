use laravel::model::create;
use laravel::session::Session;
use laravel::str::Uuid;

use crate::models::{
    AccountType, ExchangeRate, Household, HouseholdMember, HouseholdRole, SavingsAccount, User, WishlistGroup,
    WishlistPriority,
};
use crate::services::finance::{get_cached_usd_rates, lookup_pair_rate};

pub const SESSION_HOUSEHOLD_KEY: &str = "current_household_id";

pub fn generate_invite_code() -> String {
    laravel::str::random(12)
}

pub async fn create_household_with_defaults(
    owner: &User,
    name: &str,
    base_currency: &str,
) -> laravel::Result<Household> {
    let base = {
        let trimmed = base_currency.trim().to_ascii_uppercase();
        if trimmed.len() == 3 { trimmed } else { "USD".to_string() }
    };
    let display = if base == "EUR" { "USD" } else { "EUR" }.to_string();
    let secondary = if base != "GBP" && display != "GBP" {
        "GBP"
    } else if base != "USD" && display != "USD" {
        "USD"
    } else {
        "PLN"
    }
    .to_string();

    let household = create!(Household {
        name,
        base_currency: base.clone(),
        display_currency: display.clone(),
        secondary_currency: secondary.clone(),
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

    let usd_rates = get_cached_usd_rates().await;
    for quote in [&display, &secondary] {
        if quote != &base
            && let Some(rate) = lookup_pair_rate(quote, &base, &usd_rates)
        {
            let _ = create!(ExchangeRate {
                household_id: household.id,
                base_currency: quote.clone(),
                quote_currency: base.clone(),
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

pub async fn is_household_member(household_id: Uuid, user_id: u64) -> laravel::Result<bool> {
    HouseholdMember::query()
        .filter(HouseholdMember::household_id.eq(household_id) & HouseholdMember::user_id.eq(user_id))
        .exists()
        .await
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

    let household = first_or_new_household(user, "PLN").await?;
    session.put(SESSION_HOUSEHOLD_KEY, household.id.to_string());
    Ok(household)
}

/// The user's oldest household, or a new empty one in `base_currency` if they have none.
pub async fn first_or_new_household(user: &User, base_currency: &str) -> laravel::Result<Household> {
    match user_households(user).await?.into_iter().next() {
        Some(household) => Ok(household),
        None => create_household_with_defaults(user, "My Household", base_currency).await,
    }
}

/// Locks the household so that two changes to its members cannot run at once and leave it without an owner.
/// Call it inside a transaction.
pub async fn lock_household(household_id: Uuid) -> laravel::Result<Household> {
    Household::query()
        .filter(Household::id.eq(household_id))
        .lock_for_update()
        .first_or_fail()
        .await
}

pub async fn find_membership(household_id: Uuid, user_id: u64) -> laravel::Result<Option<HouseholdMember>> {
    HouseholdMember::query()
        .filter(HouseholdMember::household_id.eq(household_id) & HouseholdMember::user_id.eq(user_id))
        .with(HouseholdMember::user)
        .first()
        .await
}
