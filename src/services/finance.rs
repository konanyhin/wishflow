use std::collections::HashMap;
use std::str::FromStr;

use laravel::http::client;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{
    ActivityLog, CashflowFrequency, CashflowItem, CashflowKind, ExchangeRate, Household, SavingsAccount, WishlistGroup,
    WishlistItem, WishlistPriority, WishlistStatus,
};

pub type RateMap = HashMap<(String, String), Decimal>;

pub fn default_rates_for_pln() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        ("USD", "PLN", "4.050000"),
        ("EUR", "PLN", "4.300000"),
        ("PLN", "UAH", "10.500000"),
        ("GBP", "PLN", "5.100000"),
    ]
}

pub fn build_rate_map(rows: &[ExchangeRate]) -> RateMap {
    let mut map = HashMap::new();
    for (base, quote, val) in default_rates_for_pln() {
        if let Ok(d) = Decimal::from_str(val) {
            map.insert((base.to_string(), quote.to_string()), d);
        }
    }
    for row in rows {
        map.insert(
            (row.base_currency.to_uppercase(), row.quote_currency.to_uppercase()),
            row.rate.clone(),
        );
    }
    map
}

pub fn find_rate(from: &str, to: &str, rates: &RateMap) -> Decimal {
    let f = from.to_uppercase();
    let t = to.to_uppercase();
    if f == t {
        return Decimal::from(1);
    }
    if let Some(direct) = rates.get(&(f.clone(), t.clone())) {
        return direct.clone();
    }
    if let Some(inv) = rates.get(&(t.clone(), f.clone()))
        && !inv.is_zero()
    {
        return Decimal::from(1) / inv.clone();
    }
    if f != "PLN" && t != "PLN" {
        let f_to_pln = find_rate(&f, "PLN", rates);
        let pln_to_t = find_rate("PLN", &t, rates);
        return f_to_pln * pln_to_t;
    }
    Decimal::from(1)
}

pub fn convert_minor(amount_minor: i64, from: &str, to: &str, rates: &RateMap) -> i64 {
    if from.eq_ignore_ascii_case(to) || amount_minor == 0 {
        return amount_minor;
    }
    let rate = find_rate(from, to, rates);
    let converted = Decimal::from(amount_minor) * rate;
    converted.round(0).to_string().parse::<i64>().unwrap_or(amount_minor)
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

    let mut must_have_count = 0usize;
    let mut must_have_minor = 0i64;
    let mut optional_count = 0usize;
    let mut optional_minor = 0i64;

    let mut remaining_savings = (total_saved_minor - household.debt_minor).max(0);
    let mut cumulative_shortfall = (household.debt_minor - total_saved_minor).max(0);
    let mut waterfall = Vec::with_capacity(planned.len());

    for (item, group) in planned {
        let line_orig = item.unit_price_minor.saturating_mul(i64::from(item.quantity.max(1)));
        let total_base = convert_minor(line_orig, &item.currency, base, rates);

        match group.priority {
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
            priority: group.priority,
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
    let mut updated = 0usize;
    let pairs = fetch_nbp_rates().await;

    for (base, quote, rate) in pairs {
        let existing = ExchangeRate::query()
            .filter(
                ExchangeRate::household_id.eq(household_id)
                    & ExchangeRate::base_currency.eq(&base)
                    & ExchangeRate::quote_currency.eq(&quote),
            )
            .first()
            .await?;

        match existing {
            Some(mut row) if !row.is_manual => {
                update!(row {
                    rate,
                    fetched_at: laravel::now(),
                })
                .await?;
                updated += 1;
            }
            Some(_) => {}
            None => {
                create!(ExchangeRate {
                    household_id,
                    base_currency: base,
                    quote_currency: quote,
                    rate,
                    is_manual: false,
                    fetched_at: laravel::now(),
                })
                .await?;
                updated += 1;
            }
        }
    }

    Ok(updated)
}

async fn fetch_nbp_rates() -> Vec<(String, String, Decimal)> {
    let mut out = Vec::new();

    if let Ok(resp) = client::get("https://api.nbp.pl/api/exchangerates/tables/A/?format=json")
        .accept_json()
        .timeout(5.seconds())
        .await
        && let Ok(tables) = resp.json::<serde_json::Value>()
        && let Some(rates) = tables.get(0).and_then(|t| t.get("rates")).and_then(|r| r.as_array())
    {
        for item in rates {
            let code = item.get("code").and_then(|c| c.as_str()).unwrap_or_default();
            let mid = item.get("mid").and_then(|m| m.as_f64());
            if let Some(mid_val) = mid
                && mid_val > 0.0
                && let Ok(dec) = Decimal::from_str(&format!("{mid_val:.6}"))
            {
                match code {
                    "USD" | "EUR" | "GBP" => out.push((code.to_string(), "PLN".to_string(), dec)),
                    "UAH" => {
                        if let Ok(inv) = Decimal::from_str(&format!("{:.6}", 1.0 / mid_val)) {
                            out.push(("PLN".to_string(), "UAH".to_string(), inv));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    out
}

pub async fn refresh_all_households_rates() -> laravel::Result<()> {
    let households = Household::all().await?;
    for h in households {
        let _ = refresh_household_rates(h.id).await;
    }
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct UrlMetadata {
    pub title: Option<String>,
    pub image_url: Option<String>,
}

pub async fn fetch_url_metadata(url: &str) -> UrlMetadata {
    let trimmed = url.trim();
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return UrlMetadata {
            title: None,
            image_url: None,
        };
    }

    let Ok(resp) = client::get(trimmed)
        .header("User-Agent", "Mozilla/5.0 (compatible; Wishflow/1.0)")
        .timeout(4.seconds())
        .await
    else {
        return UrlMetadata {
            title: None,
            image_url: None,
        };
    };

    let html = resp.text();
    let title = extract_meta(&html, "og:title").or_else(|| extract_html_title(&html));
    let image_url = extract_meta(&html, "og:image");

    UrlMetadata { title, image_url }
}

fn extract_meta(html: &str, property: &str) -> Option<String> {
    let lower = html.to_lowercase();
    let needle = format!("property=\"{property}\"");
    let pos = lower
        .find(&needle)
        .or_else(|| lower.find(&format!("name=\"{property}\"")))?;
    let window_start = pos.saturating_sub(200);
    let window_end = (pos + 400).min(html.len());
    let snippet = &html[window_start..window_end];
    let tag_start = snippet[..pos - window_start].rfind('<')?;
    let tag_end = snippet[pos - window_start..].find('>')? + (pos - window_start);
    let tag = &snippet[tag_start..=tag_end];

    let tag_lower = tag.to_lowercase();
    let content_idx = tag_lower.find("content=")?;
    let rest = &tag[content_idx + 8..];
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let val_end = rest[1..].find(quote)?;
    let value = rest[1..1 + val_end].trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn extract_html_title(html: &str) -> Option<String> {
    let lower = html.to_lowercase();
    let start = lower.find("<title")?;
    let after_open = lower[start..].find('>')? + start + 1;
    let end = lower[after_open..].find("</title>")? + after_open;
    let title = html[after_open..end].trim();
    if title.is_empty() {
        None
    } else {
        Some(title.to_string())
    }
}
