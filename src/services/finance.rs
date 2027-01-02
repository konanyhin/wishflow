use std::collections::{BTreeSet, HashMap, HashSet};
use std::str::FromStr;
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, Instant};

use laravel::http::client;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{
    ActivityLog, CashflowFrequency, CashflowItem, CashflowKind, ExchangeRate, Household, SavingsAccount, WishlistGroup,
    WishlistItem, WishlistItemDependency, WishlistPriority, WishlistStatus,
};

pub type RateMap = HashMap<(String, String), Decimal>;

const FX_CACHE_TTL: Duration = Duration::from_secs(12 * 60 * 60);

type CachedUsdRates = (Instant, HashMap<String, Decimal>);

static LIVE_USD_RATES_CACHE: OnceLock<RwLock<Option<CachedUsdRates>>> = OnceLock::new();

/// Fallback rates expressed as units of currency per 1 USD (used if live API is unreachable).
pub fn fallback_usd_rates() -> HashMap<String, Decimal> {
    let entries: &[(&str, &str)] = &[
        ("USD", "1.000000"),
        ("EUR", "0.920000"),
        ("GBP", "0.790000"),
        ("PLN", "4.050000"),
        ("UAH", "41.500000"),
        ("CHF", "0.880000"),
        ("CAD", "1.390000"),
        ("AUD", "1.530000"),
        ("JPY", "154.000000"),
        ("CZK", "23.400000"),
        ("SEK", "10.700000"),
        ("NOK", "11.000000"),
        ("DKK", "6.860000"),
        ("HUF", "375.000000"),
        ("RON", "4.580000"),
        ("BGN", "1.800000"),
        ("TRY", "34.500000"),
        ("BRL", "5.800000"),
        ("MXN", "20.200000"),
        ("INR", "84.400000"),
        ("CNY", "7.240000"),
        ("KRW", "1395.000000"),
        ("SGD", "1.340000"),
        ("HKD", "7.780000"),
        ("NZD", "1.690000"),
        ("ZAR", "18.100000"),
        ("ILS", "3.740000"),
        ("AED", "3.672500"),
        ("SAR", "3.750000"),
        ("THB", "34.600000"),
        ("MYR", "4.450000"),
        ("IDR", "15850.000000"),
        ("PHP", "58.800000"),
        ("VND", "25400.000000"),
        ("TWD", "32.500000"),
        ("ISK", "138.000000"),
        ("RSD", "107.800000"),
        ("GEL", "2.730000"),
        ("KZT", "495.000000"),
    ];

    let mut map = HashMap::with_capacity(entries.len());
    for (code, val) in entries {
        if let Ok(d) = Decimal::from_str(val) {
            map.insert((*code).to_string(), d);
        }
    }
    map
}

/// Returns `None` when the rate provider is unreachable or sends no usable rates.
async fn fetch_live_usd_rates() -> Option<HashMap<String, Decimal>> {
    let resp = client::get("https://open.er-api.com/v6/latest/USD")
        .accept_json()
        .timeout(4.seconds())
        .await
        .ok()?;
    let body = resp.json::<serde_json::Value>().ok()?;
    let rates = body.get("rates")?.as_object()?;

    let mut map = HashMap::with_capacity(rates.len());
    for (code, val) in rates {
        if code.len() == 3
            && code.chars().all(|c| c.is_ascii_alphabetic())
            && let Some(num) = val.as_f64()
            && num > 0.0
            && let Ok(dec) = Decimal::from_str(&format!("{num:.6}"))
        {
            map.insert(code.to_ascii_uppercase(), dec);
        }
    }
    (!map.is_empty()).then_some(map)
}

async fn fetch_usd_rates_or_fallback() -> HashMap<String, Decimal> {
    let mut map = fallback_usd_rates();
    map.extend(fetch_live_usd_rates().await.unwrap_or_default());

    let lock = LIVE_USD_RATES_CACHE.get_or_init(|| RwLock::new(None));
    if let Ok(mut guard) = lock.write() {
        *guard = Some((Instant::now(), map.clone()));
    }
    map
}

pub async fn get_cached_usd_rates() -> HashMap<String, Decimal> {
    let lock = LIVE_USD_RATES_CACHE.get_or_init(|| RwLock::new(None));
    if let Ok(guard) = lock.read()
        && let Some((fetched_at, ref cached)) = *guard
        && fetched_at.elapsed() < FX_CACHE_TTL
    {
        return cached.clone();
    }
    fetch_usd_rates_or_fallback().await
}

pub async fn available_currencies() -> Vec<String> {
    let rates = get_cached_usd_rates().await;
    let sorted: BTreeSet<String> = rates.into_keys().collect();
    sorted.into_iter().collect()
}

pub fn lookup_pair_rate(from: &str, to: &str, usd_rates: &HashMap<String, Decimal>) -> Option<Decimal> {
    let f = from.to_ascii_uppercase();
    let t = to.to_ascii_uppercase();
    if f == t {
        return Some(Decimal::from(1));
    }
    let from_per_usd = usd_rates.get(&f)?;
    let to_per_usd = usd_rates.get(&t)?;
    if from_per_usd.is_zero() {
        return None;
    }
    Some((to_per_usd.clone() / from_per_usd.clone()).round(6))
}

pub fn build_rate_map(rows: &[ExchangeRate]) -> RateMap {
    let mut map: RateMap = rows
        .iter()
        .map(|row| {
            (
                (row.base_currency.to_uppercase(), row.quote_currency.to_uppercase()),
                row.rate.clone(),
            )
        })
        .collect();

    // A saved rate wins over the built-in approximation in both directions.
    for (code, per_usd) in fallback_usd_rates() {
        let pair = ("USD".to_string(), code.clone());
        if code != "USD" && !map.contains_key(&pair) && !map.contains_key(&(code, "USD".to_string())) {
            map.insert(pair, per_usd);
        }
    }
    map
}

fn find_direct_or_inverse(from: &str, to: &str, rates: &RateMap) -> Option<Decimal> {
    if from == to {
        return Some(Decimal::from(1));
    }
    if let Some(direct) = rates.get(&(from.to_string(), to.to_string())) {
        return Some(direct.clone());
    }
    if let Some(inv) = rates.get(&(to.to_string(), from.to_string()))
        && !inv.is_zero()
    {
        return Some(Decimal::from(1) / inv.clone());
    }
    None
}

pub fn find_rate(from: &str, to: &str, rates: &RateMap) -> Decimal {
    let f = from.to_uppercase();
    let t = to.to_uppercase();
    if let Some(direct) = find_direct_or_inverse(&f, &t, rates) {
        return direct;
    }
    for pivot in ["USD", "PLN", "EUR"] {
        if f != pivot
            && t != pivot
            && let (Some(f_to_p), Some(p_to_t)) = (
                find_direct_or_inverse(&f, pivot, rates),
                find_direct_or_inverse(pivot, &t, rates),
            )
        {
            return f_to_p * p_to_t;
        }
    }
    Decimal::from(1)
}

/// ISO 4217 currencies without a smaller unit. Keep in sync with `ZERO_DECIMAL_CURRENCIES` in `lib/money.ts`.
const ZERO_DECIMAL_CURRENCIES: [&str; 17] = [
    "BIF", "CLP", "DJF", "GNF", "ISK", "JPY", "KMF", "KRW", "PYG", "RWF", "UGX", "UYI", "VND", "VUV", "XAF", "XOF",
    "XPF",
];

fn has_no_decimals(currency: &str) -> bool {
    ZERO_DECIMAL_CURRENCIES
        .iter()
        .any(|code| code.eq_ignore_ascii_case(currency))
}

/// Amounts are stored in hundredths in every currency, also in those that have no smaller unit.
pub fn format_amount(amount_minor: i64, currency: &str) -> String {
    let amount = amount_minor as f64 / 100.0;
    if has_no_decimals(currency) {
        format!("{:.0} {currency}", amount.round())
    } else {
        format!("{amount:.2} {currency}")
    }
}

pub fn convert_minor(amount_minor: i64, from: &str, to: &str, rates: &RateMap) -> i64 {
    if from.eq_ignore_ascii_case(to) || amount_minor == 0 {
        return amount_minor;
    }
    let rate = find_rate(from, to, rates);
    let converted = Decimal::from(amount_minor) * rate;
    // A conversion to yen gives whole yen, so that what is saved matches what is shown.
    converted
        .round(if has_no_decimals(to) { -2 } else { 0 })
        .to_string()
        .parse::<i64>()
        .unwrap_or(amount_minor)
}

pub fn normalize_to_monthly_minor(amount_minor: i64, frequency: CashflowFrequency) -> i64 {
    match frequency {
        CashflowFrequency::Monthly => amount_minor,
        CashflowFrequency::Yearly => (Decimal::from(amount_minor) / Decimal::from(12))
            .round(0)
            .to_string()
            .parse::<i64>()
            .unwrap_or(0),
        CashflowFrequency::Weekly => (Decimal::from(amount_minor) * Decimal::from(52) / Decimal::from(12))
            .round(0)
            .to_string()
            .parse::<i64>()
            .unwrap_or(0),
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct WaterfallItemDto {
    pub id: Uuid,
    pub group_id: Uuid,
    pub group_name: String,
    pub priority: WishlistPriority,
    /// The item this one was moved ahead for, when something needs it earlier than its own place in the queue.
    pub required_by: Option<String>,
    pub name: String,
    pub quantity: i32,
    pub unit_price_minor: i64,
    pub currency: String,
    pub total_base_minor: i64,
    pub funded_minor: i64,
    pub funding_percent: u8,
    pub eta_months: Option<f64>,
    pub url: Option<String>,
    pub image_url: Option<String>,
    pub status: WishlistStatus,
    pub assigned_to_id: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DashboardSummary {
    pub base_currency: String,
    pub display_currency: String,
    pub secondary_currency: String,
    pub must_have_count: usize,
    pub must_have_minor: i64,
    pub optional_count: usize,
    pub optional_minor: i64,
    pub total_wishlist_minor: i64,
    pub debt_minor: i64,
    pub total_needed_minor: i64,
    pub total_saved_minor: i64,
    pub remaining_minor: i64,
    pub monthly_income_minor: i64,
    pub monthly_expenses_minor: i64,
    pub monthly_surplus_minor: i64,
    pub months_to_goal: Option<f64>,
    pub base_to_display_rate: String,
    pub base_to_secondary_rate: String,
    pub waterfall: Vec<WaterfallItemDto>,
}

pub fn compute_dashboard(
    household: &Household,
    rates: &RateMap,
    savings: &[SavingsAccount],
    cashflows: &[CashflowItem],
    groups: &[WishlistGroup],
    items: &[WishlistItem],
    dependencies: &[WishlistItemDependency],
) -> DashboardSummary {
    let base = &household.base_currency;

    let total_saved_minor: i64 = savings
        .iter()
        .filter(|a| a.include_in_total)
        .map(|a| convert_minor(a.balance_minor, &a.currency, base, rates))
        .sum();

    let mut monthly_income_minor: i64 = 0;
    let mut monthly_expenses_minor: i64 = 0;
    for cf in cashflows.iter().filter(|c| c.is_active) {
        let monthly = normalize_to_monthly_minor(cf.amount_minor, cf.frequency);
        let in_base = convert_minor(monthly, &cf.currency, base, rates);
        match cf.kind {
            CashflowKind::Income => monthly_income_minor += in_base,
            CashflowKind::Expense => monthly_expenses_minor += in_base,
        }
    }
    let monthly_surplus_minor = monthly_income_minor - monthly_expenses_minor;

    let planned = purchase_queue(groups, items, dependencies);

    let mut must_have_count = 0usize;
    let mut must_have_minor = 0i64;
    let mut optional_count = 0usize;
    let mut optional_minor = 0i64;

    let mut remaining_savings = (total_saved_minor - household.debt_minor).max(0);
    let mut cumulative_shortfall = (household.debt_minor - total_saved_minor).max(0);
    let mut waterfall = Vec::with_capacity(planned.len());

    for entry in planned {
        let QueuedItem {
            item,
            group,
            priority,
            required_by,
        } = entry;
        let line_orig = item.unit_price_minor.saturating_mul(i64::from(item.quantity.max(1)));
        let total_base = convert_minor(line_orig, &item.currency, base, rates);

        match priority {
            WishlistPriority::MustHave => {
                must_have_count += item.quantity.max(1) as usize;
                must_have_minor += total_base;
            }
            WishlistPriority::Optional => {
                optional_count += item.quantity.max(1) as usize;
                optional_minor += total_base;
            }
        }

        let funded = remaining_savings.min(total_base).max(0);
        remaining_savings = (remaining_savings - funded).max(0);
        let shortfall = (total_base - funded).max(0);
        cumulative_shortfall += shortfall;

        let funding_percent = if total_base <= 0 {
            100
        } else {
            ((funded.saturating_mul(100)) / total_base).clamp(0, 100) as u8
        };

        let eta_months = if shortfall == 0 {
            Some(0.0)
        } else if monthly_surplus_minor > 0 {
            Some((cumulative_shortfall as f64 / monthly_surplus_minor as f64 * 10.0).round() / 10.0)
        } else {
            None
        };

        waterfall.push(WaterfallItemDto {
            id: item.id,
            group_id: group.id,
            group_name: group.name.clone(),
            priority,
            required_by: required_by.map(|dependent| dependent.name.clone()),
            name: item.name.clone(),
            quantity: item.quantity,
            unit_price_minor: item.unit_price_minor,
            currency: item.currency.clone(),
            total_base_minor: total_base,
            funded_minor: funded,
            funding_percent,
            eta_months,
            url: item.url.clone(),
            image_url: item.image_url.clone(),
            status: item.status,
            assigned_to_id: item.assigned_to_id,
        });
    }

    let total_wishlist_minor = must_have_minor + optional_minor;
    let total_needed_minor = total_wishlist_minor + household.debt_minor;
    let remaining_minor = (total_needed_minor - total_saved_minor).max(0);

    let months_to_goal = if remaining_minor == 0 {
        Some(0.0)
    } else if monthly_surplus_minor > 0 {
        Some((remaining_minor as f64 / monthly_surplus_minor as f64 * 100.0).round() / 100.0)
    } else {
        None
    };

    let base_to_display_rate = find_rate(base, &household.display_currency, rates).to_string();
    let base_to_secondary_rate = find_rate(base, &household.secondary_currency, rates).to_string();

    DashboardSummary {
        base_currency: household.base_currency.clone(),
        display_currency: household.display_currency.clone(),
        secondary_currency: household.secondary_currency.clone(),
        must_have_count,
        must_have_minor,
        optional_count,
        optional_minor,
        total_wishlist_minor,
        debt_minor: household.debt_minor,
        total_needed_minor,
        total_saved_minor,
        remaining_minor,
        monthly_income_minor,
        monthly_expenses_minor,
        monthly_surplus_minor,
        months_to_goal,
        base_to_display_rate,
        base_to_secondary_rate,
        waterfall,
    }
}

struct QueuedItem<'a> {
    item: &'a WishlistItem,
    group: &'a WishlistGroup,
    priority: WishlistPriority,
    required_by: Option<&'a WishlistItem>,
}

/// Orders planned items by priority, then moves each required item ahead of the first item that needs it.
/// A moved item takes over that item's priority, because the one cannot be used without the other.
fn purchase_queue<'a>(
    groups: &'a [WishlistGroup],
    items: &'a [WishlistItem],
    dependencies: &[WishlistItemDependency],
) -> Vec<QueuedItem<'a>> {
    let group_map: HashMap<Uuid, &WishlistGroup> = groups.iter().map(|g| (g.id, g)).collect();
    let mut planned: Vec<(&WishlistItem, &WishlistGroup)> = items
        .iter()
        .filter(|i| i.status == WishlistStatus::Planned)
        .filter_map(|i| group_map.get(&i.group_id).map(|g| (i, *g)))
        .collect();

    planned.sort_by_key(|(item, group)| {
        let prio_rank = match group.priority {
            WishlistPriority::MustHave => 0,
            WishlistPriority::Optional => 1,
        };
        (prio_rank, group.position, item.position, item.created_at)
    });

    let places: HashMap<Uuid, usize> = planned.iter().enumerate().map(|(i, (item, _))| (item.id, i)).collect();
    let mut required_places: Vec<Vec<usize>> = vec![Vec::new(); planned.len()];
    for dependency in dependencies {
        if let (Some(&item), Some(&required)) = (
            places.get(&dependency.item_id),
            places.get(&dependency.required_item_id),
        ) {
            required_places[item].push(required);
        }
    }
    for required in &mut required_places {
        required.sort_unstable();
    }

    let mut queue = Vec::with_capacity(planned.len());
    let mut visited = HashSet::new();
    for place in 0..planned.len() {
        let priority = planned[place].1.priority;
        enqueue(
            place,
            None,
            priority,
            &planned,
            &required_places,
            &mut visited,
            &mut queue,
        );
    }
    queue
}

fn enqueue<'a>(
    place: usize,
    required_by: Option<&'a WishlistItem>,
    priority: WishlistPriority,
    planned: &[(&'a WishlistItem, &'a WishlistGroup)],
    required_places: &[Vec<usize>],
    visited: &mut HashSet<usize>,
    queue: &mut Vec<QueuedItem<'a>>,
) {
    if !visited.insert(place) {
        return;
    }

    let (item, group) = planned[place];
    for &required in &required_places[place] {
        enqueue(required, Some(item), priority, planned, required_places, visited, queue);
    }
    queue.push(QueuedItem {
        item,
        group,
        priority,
        required_by,
    });
}

pub async fn record_activity(household_id: Uuid, user_id: u64, action: &str, summary: impl Into<String>) {
    let summary_str = summary.into();
    let _ = create!(ActivityLog {
        household_id,
        user_id,
        action,
        summary: summary_str,
        created_at: laravel::now(),
    })
    .await;
}

pub async fn refresh_household_rates(household_id: Uuid) -> laravel::Result<usize> {
    // Saved rates are better than the built-in approximations, so an outage leaves them alone.
    let Some(usd_rates) = fetch_live_usd_rates().await else {
        return Ok(0);
    };
    apply_usd_rates(household_id, &usd_rates).await
}

async fn apply_usd_rates(household_id: Uuid, usd_rates: &HashMap<String, Decimal>) -> laravel::Result<usize> {
    let existing_rows = ExchangeRate::query()
        .filter(ExchangeRate::household_id.eq(household_id))
        .get()
        .await?;

    let mut updated = 0usize;
    for mut row in existing_rows {
        if row.is_manual {
            continue;
        }
        if let Some(new_rate) = lookup_pair_rate(&row.base_currency, &row.quote_currency, usd_rates) {
            update!(row {
                rate: new_rate,
                fetched_at: laravel::now(),
            })
            .await?;
            updated += 1;
        }
    }

    Ok(updated)
}

pub async fn refresh_all_households_rates() -> laravel::Result<()> {
    let Some(usd_rates) = fetch_live_usd_rates().await else {
        tracing::warn!("exchange rate provider unavailable; keeping saved rates");
        return Ok(());
    };
    for household in Household::all().await? {
        apply_usd_rates(household.id, &usd_rates).await?;
    }
    Ok(())
}
