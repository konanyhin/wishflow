use std::collections::{HashMap, HashSet};

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{
    CashflowItem, ExchangeRate, Household, SavingsAccount, User, WishlistGroup, WishlistItem, WishlistItemDependency,
    WishlistPriority, WishlistStatus,
};
use crate::services::finance::{RateMap, build_rate_map, compute_dashboard, convert_minor, record_activity};
use crate::services::household::{ChosenHousehold, is_household_member, resolve_current_household, user_households};
use crate::services::product_parser::{UrlMetadata, fetch_url_metadata};

pub async fn index(Authenticated(user): Authenticated<User>, chosen: ChosenHousehold) -> laravel::Result<Page> {
    let household = resolve_current_household(&chosen, &user).await?;

    let groups = WishlistGroup::query()
        .filter(WishlistGroup::household_id.eq(household.id))
        .order_by(WishlistGroup::position.asc())
        .get()
        .await?;

    let items = WishlistItem::query()
        .filter(WishlistItem::household_id.eq(household.id))
        .with((WishlistItem::added_by, WishlistItem::assigned_to))
        .order_by(WishlistItem::position.asc())
        .get()
        .await?;

    let dependencies = WishlistItemDependency::query()
        .filter(WishlistItemDependency::household_id.eq(household.id))
        .get()
        .await?;

    let item_lookup: HashMap<Uuid, &WishlistItem> = items.iter().map(|i| (i.id, i)).collect();
    let mut deps_by_item: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for dep in &dependencies {
        if item_lookup.contains_key(&dep.required_item_id) {
            deps_by_item.entry(dep.item_id).or_default().push(dep.required_item_id);
        }
    }

    let rates = ExchangeRate::query()
        .filter(ExchangeRate::household_id.eq(household.id))
        .get()
        .await?;

    let savings = SavingsAccount::query()
        .filter(SavingsAccount::household_id.eq(household.id))
        .order_by(SavingsAccount::created_at.asc())
        .get()
        .await?;

    let cashflows = CashflowItem::query()
        .filter(CashflowItem::household_id.eq(household.id))
        .get()
        .await?;

    let rate_map = build_rate_map(&rates);
    let summary = compute_dashboard(
        &household,
        &rate_map,
        &savings,
        &cashflows,
        &groups,
        &items,
        &dependencies,
    );
    let item_dtos: Vec<serde_json::Value> = items
        .iter()
        .map(|i| {
            let line_minor = i.unit_price_minor.saturating_mul(i64::from(i.quantity.max(1)));
            let total_base_minor = convert_minor(line_minor, &i.currency, &household.base_currency, &rate_map);
            let req_ids = deps_by_item.get(&i.id).cloned().unwrap_or_default();
            let req_items: Vec<serde_json::Value> = req_ids
                .iter()
                .filter_map(|req_id| item_lookup.get(req_id))
                .map(|req| {
                    json!({
                        "id": req.id,
                        "name": req.name,
                        "status": req.status,
                    })
                })
                .collect();
            json!({
                "id": i.id,
                "group_id": i.group_id,
                "name": i.name,
                "quantity": i.quantity,
                "unit_price_minor": i.unit_price_minor,
                "currency": i.currency,
                "total_base_minor": total_base_minor,
                "url": i.url,
                "image_url": i.image_url,
                "status": i.status,
                "is_public": i.is_public,
                "position": i.position,
                "notes": i.notes,
                "purchased_at": i.purchased_at,
                "added_by_id": i.added_by_id,
                "added_by_name": i.added_by.name,
                "assigned_to_id": i.assigned_to_id,
                "assigned_to_name": i.assigned_to.as_ref().map(|u| u.name.as_str()),
                "required_item_ids": req_ids,
                "required_items": req_items,
            })
        })
        .collect();

    let savings: Vec<serde_json::Value> = savings
        .iter()
        .map(|account| {
            json!({
                "id": account.id,
                "name": account.name,
                "currency": account.currency,
                "balance_minor": account.balance_minor,
                "account_type": account.account_type,
                "include_in_total": account.include_in_total,
                "base_minor": convert_minor(
                    account.balance_minor,
                    &account.currency,
                    &household.base_currency,
                    &rate_map,
                ),
            })
        })
        .collect();

    Ok(inertia::render(
        "Wishlist/Index",
        props! {
            groups,
            items => item_dtos,
            rates,
            savings,
            summary,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreGroupForm {
    #[validate(required, max_length(100))]
    pub name: String,
    pub priority: WishlistPriority,
    pub target_date: Option<Date>,
}

pub async fn store_group(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Valid(form): Valid<StoreGroupForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let max_pos = WishlistGroup::query()
        .filter(WishlistGroup::household_id.eq(household.id))
        .max(WishlistGroup::position)
        .await?
        .unwrap_or(-1);

    let group = create!(WishlistGroup {
        household_id: household.id,
        name: form.name.trim(),
        priority: form.priority,
        target_date: form.target_date,
        position: max_pos + 1,
    })
    .await?;

    record_activity(
        household.id,
        user.id,
        "group.created",
        format!("Created wishlist group \"{}\"", group.name),
    )
    .await;
    inertia::flash("toast", json!({ "color": "success", "title": "Group created" }))?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateGroupForm {
    #[validate(required, max_length(100))]
    pub name: String,
    pub priority: WishlistPriority,
    pub target_date: Option<Date>,
}

pub async fn update_group(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
    Valid(form): Valid<UpdateGroupForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let mut group = WishlistGroup::query()
        .filter(WishlistGroup::id.eq(id) & WishlistGroup::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    update!(group {
        name: form.name.trim(),
        priority: form.priority,
        target_date: form.target_date,
    })
    .await?;

    inertia::flash("toast", json!({ "color": "success", "title": "Group updated" }))?;
    Ok(Redirect::back())
}

pub async fn destroy_group(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let group = WishlistGroup::query()
        .filter(WishlistGroup::id.eq(id) & WishlistGroup::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    let name = group.name.clone();
    group.delete().await?;
    record_activity(
        household.id,
        user.id,
        "group.deleted",
        format!("Deleted group \"{name}\""),
    )
    .await;
    inertia::flash("toast", json!({ "color": "neutral", "title": "Group deleted" }))?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReorderGroupsForm {
    pub group_ids: Vec<Uuid>,
}

pub async fn reorder_groups(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Valid(form): Valid<ReorderGroupsForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let existing = WishlistGroup::query()
        .filter(WishlistGroup::household_id.eq(household.id))
        .order_by(WishlistGroup::position.asc())
        .get()
        .await?;

    let mut ordered: Vec<WishlistGroup> = Vec::with_capacity(existing.len());
    let mut remaining: Vec<WishlistGroup> = existing;

    for target_id in &form.group_ids {
        if let Some(idx) = remaining.iter().position(|g| g.id == *target_id) {
            ordered.push(remaining.remove(idx));
        }
    }
    ordered.extend(remaining);

    for (pos, mut group) in ordered.into_iter().enumerate() {
        let new_pos = pos as i32;
        if group.position != new_pos {
            update!(group { position: new_pos }).await?;
        }
    }

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreItemForm {
    pub group_id: Uuid,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(min_value(1), max_value(999))]
    pub quantity: Option<i32>,
    #[validate(min_value(0))]
    pub unit_price_minor: i64,
    #[validate(required, max_length(3))]
    pub currency: String,
    pub url: Option<String>,
    pub image_url: Option<String>,
    pub assigned_to_id: Option<u64>,
    pub is_public: Option<bool>,
    pub notes: Option<String>,
    pub required_item_ids: Option<Vec<Uuid>>,
}

fn sanitize_optional_http_url(raw: Option<String>) -> Result<Option<String>, &'static str> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.len() > 2048 {
        return Err("URL must be 2048 characters or fewer");
    }
    let parsed = url::Url::parse(trimmed).map_err(|_| "Enter a valid http:// or https:// URL")?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("Only http:// and https:// URLs are allowed");
    }
    Ok(Some(trimmed.to_string()))
}

pub async fn store_item(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Valid(form): Valid<StoreItemForm>,
) -> laravel::Result<Redirect> {
    let safe_url = match sanitize_optional_http_url(form.url) {
        Ok(val) => val,
        Err(msg) => invalid!(url => msg),
    };
    let safe_image_url = match sanitize_optional_http_url(form.image_url) {
        Ok(val) => val,
        Err(msg) => invalid!(image_url => msg),
    };

    let household = resolve_current_household(&chosen, &user).await?;
    let group = WishlistGroup::query()
        .filter(WishlistGroup::id.eq(form.group_id) & WishlistGroup::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    if let Some(assignee_id) = form.assigned_to_id
        && !is_household_member(household.id, assignee_id).await?
    {
        invalid!(assigned_to_id => "Choose a member of this household.");
    }

    let max_pos = WishlistItem::query()
        .filter(WishlistItem::group_id.eq(group.id))
        .max(WishlistItem::position)
        .await?
        .unwrap_or(-1);

    let qty = form.quantity.unwrap_or(1).max(1);
    let item = create!(WishlistItem {
        household_id: household.id,
        group_id: group.id,
        added_by_id: user.id,
        assigned_to_id: form.assigned_to_id,
        name: form.name.trim(),
        quantity: qty,
        unit_price_minor: form.unit_price_minor,
        currency: form.currency.to_uppercase(),
        url: safe_url,
        image_url: safe_image_url,
        status: WishlistStatus::Planned,
        is_public: form.is_public.unwrap_or(false),
        position: max_pos + 1,
        notes: form.notes,
    })
    .await?;

    if let Some(req_ids) = form.required_item_ids.as_deref() {
        sync_item_dependencies(household.id, item.id, req_ids).await?;
    }

    record_activity(
        household.id,
        user.id,
        "item.created",
        format!(
            "Added {} ({:.2} {})",
            item.name,
            (item.unit_price_minor * i64::from(item.quantity)) as f64 / 100.0,
            item.currency
        ),
    )
    .await;

    inertia::flash("toast", json!({ "color": "success", "title": "Item added" }))?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateItemForm {
    pub group_id: Uuid,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(min_value(1), max_value(999))]
    pub quantity: Option<i32>,
    #[validate(min_value(0))]
    pub unit_price_minor: i64,
    #[validate(required, max_length(3))]
    pub currency: String,
    pub url: Option<String>,
    pub image_url: Option<String>,
    pub assigned_to_id: Option<u64>,
    pub is_public: Option<bool>,
    pub notes: Option<String>,
    pub required_item_ids: Option<Vec<Uuid>>,
}

pub async fn update_item(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
    Valid(form): Valid<UpdateItemForm>,
) -> laravel::Result<Redirect> {
    let safe_url = match sanitize_optional_http_url(form.url) {
        Ok(val) => val,
        Err(msg) => invalid!(url => msg),
    };
    let safe_image_url = match sanitize_optional_http_url(form.image_url) {
        Ok(val) => val,
        Err(msg) => invalid!(image_url => msg),
    };

    let household = resolve_current_household(&chosen, &user).await?;
    let _group = WishlistGroup::query()
        .filter(WishlistGroup::id.eq(form.group_id) & WishlistGroup::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    let mut item = WishlistItem::query()
        .filter(WishlistItem::id.eq(id) & WishlistItem::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    // Items assigned to a since-removed member stay editable.
    if let Some(assignee_id) = form.assigned_to_id
        && item.assigned_to_id != Some(assignee_id)
        && !is_household_member(household.id, assignee_id).await?
    {
        invalid!(assigned_to_id => "Choose a member of this household.");
    }

    update!(item {
        group_id: form.group_id,
        name: form.name.trim(),
        quantity: form.quantity.unwrap_or(1).max(1),
        unit_price_minor: form.unit_price_minor,
        currency: form.currency.to_uppercase(),
        url: safe_url,
        image_url: safe_image_url,
        assigned_to_id: form.assigned_to_id,
        is_public: form.is_public.unwrap_or(item.is_public),
        notes: form.notes,
    })
    .await?;

    if let Some(req_ids) = form.required_item_ids.as_deref() {
        sync_item_dependencies(household.id, item.id, req_ids).await?;
    }

    inertia::flash("toast", json!({ "color": "success", "title": "Item updated" }))?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct TogglePurchasedForm {
    pub savings_account_id: Option<Uuid>,
}

pub async fn toggle_purchased(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
    Valid(form): Valid<TogglePurchasedForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let (item, refund) = db::transaction(async |_| {
        let mut item = WishlistItem::query()
            .filter(WishlistItem::id.eq(id) & WishlistItem::household_id.eq(household.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        let refund = if item.status == WishlistStatus::Purchased {
            undo_purchase(&mut item).await?
        } else {
            purchase(&mut item, form.savings_account_id).await?;
            None
        };

        Ok((item, refund))
    })
    .await?;

    let (action, summary) = match (item.status, &refund) {
        (WishlistStatus::Purchased, _) => ("item.purchased", format!("Purchased \"{}\"", item.name)),
        (_, Some(refund)) => (
            "item.unpurchased",
            format!("Moved \"{}\" back to planned and returned {refund}", item.name),
        ),
        (_, None) => ("item.unpurchased", format!("Moved \"{}\" back to planned", item.name)),
    };
    record_activity(household.id, user.id, action, summary).await;

    inertia::flash(
        "toast",
        json!({
            "color": "success",
            "title": "Status updated",
            "description": refund.map(|refund| format!("Returned {refund}")),
        }),
    )?;
    Ok(Redirect::back())
}

async fn purchase(item: &mut WishlistItem, savings_account_id: Option<Uuid>) -> laravel::Result<()> {
    update!(item {
        status: WishlistStatus::Purchased,
        purchased_at: Some(laravel::now()),
    })
    .await?;

    let Some(mut account) = lock_savings_account(item.household_id, savings_account_id).await? else {
        return Ok(());
    };

    let price_minor = item.unit_price_minor.saturating_mul(i64::from(item.quantity.max(1)));
    let rates = household_rate_map(item.household_id).await?;
    let deducted_minor =
        convert_minor(price_minor, &item.currency, &account.currency, &rates).min(account.balance_minor.max(0));

    update!(account {
        balance_minor: account.balance_minor - deducted_minor,
    })
    .await?;
    update!(item {
        deducted_account_id: Some(account.id),
        deducted_minor: Some(deducted_minor),
        deducted_currency: Some(account.currency.clone()),
    })
    .await?;

    Ok(())
}

/// Returns a description of the money put back, if any.
async fn undo_purchase(item: &mut WishlistItem) -> laravel::Result<Option<String>> {
    let account = lock_savings_account(item.household_id, item.deducted_account_id).await?;
    let deduction = item.deducted_minor.zip(item.deducted_currency.clone());

    update!(item {
        status: WishlistStatus::Planned,
        purchased_at: None::<laravel::time::Timestamp>,
        deducted_account_id: None::<Uuid>,
        deducted_minor: None::<i64>,
        deducted_currency: None::<String>,
    })
    .await?;

    let (Some(mut account), Some((deducted_minor, currency))) = (account, deduction) else {
        return Ok(None);
    };
    if deducted_minor == 0 {
        return Ok(None);
    }

    // The account's currency may have been changed since the purchase.
    let rates = household_rate_map(item.household_id).await?;
    let refund_minor = convert_minor(deducted_minor, &currency, &account.currency, &rates);
    update!(account {
        balance_minor: account.balance_minor.saturating_add(refund_minor),
    })
    .await?;

    Ok(Some(format!(
        "{:.2} {} to {}",
        refund_minor as f64 / 100.0,
        account.currency,
        account.name
    )))
}

async fn lock_savings_account(household_id: Uuid, id: Option<Uuid>) -> laravel::Result<Option<SavingsAccount>> {
    let Some(id) = id else {
        return Ok(None);
    };

    SavingsAccount::query()
        .filter(SavingsAccount::id.eq(id) & SavingsAccount::household_id.eq(household_id))
        .lock_for_update()
        .first()
        .await
}

async fn household_rate_map(household_id: Uuid) -> laravel::Result<RateMap> {
    let rates = ExchangeRate::query()
        .filter(ExchangeRate::household_id.eq(household_id))
        .get()
        .await?;

    Ok(build_rate_map(&rates))
}

pub async fn destroy_item(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let item = WishlistItem::query()
        .filter(WishlistItem::id.eq(id) & WishlistItem::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    let name = item.name.clone();
    item.delete().await?;
    record_activity(household.id, user.id, "item.deleted", format!("Removed \"{name}\"")).await;
    inertia::flash("toast", json!({ "color": "neutral", "title": "Item removed" }))?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReorderItemForm {
    pub direction: String,
}

pub async fn reorder_item(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
    Valid(form): Valid<ReorderItemForm>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let item = WishlistItem::query()
        .filter(WishlistItem::id.eq(id) & WishlistItem::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    let mut siblings = WishlistItem::query()
        .filter(WishlistItem::group_id.eq(item.group_id) & WishlistItem::status.eq(WishlistStatus::Planned))
        .order_by(WishlistItem::position.asc())
        .get()
        .await?;

    if let Some(idx) = siblings.iter().position(|s| s.id == item.id) {
        let swap_idx = match form.direction.as_str() {
            "up" if idx > 0 => Some(idx - 1),
            "down" if idx + 1 < siblings.len() => Some(idx + 1),
            _ => None,
        };
        if let Some(target) = swap_idx {
            siblings.swap(idx, target);
            for (pos, s) in siblings.iter_mut().enumerate() {
                let p = pos as i32;
                if s.position != p {
                    update!(*s { position: p }).await?;
                }
            }
        }
    }

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct FetchUrlMetaForm {
    #[validate(required)]
    pub url: String,
}

pub async fn fetch_url_meta(Valid(form): Valid<FetchUrlMetaForm>) -> Json<UrlMetadata> {
    Json(fetch_url_metadata(&form.url).await)
}

pub async fn toggle_public(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let mut item = WishlistItem::query()
        .filter(WishlistItem::id.eq(id) & WishlistItem::household_id.eq(household.id))
        .first_or_fail()
        .await?;

    let next_public = !item.is_public;
    update!(item { is_public: next_public }).await?;

    let title = if next_public {
        "Item is now visible on public wishlist"
    } else {
        "Item hidden from public wishlist"
    };
    inertia::flash("toast", json!({ "color": "success", "title": title }))?;

    Ok(Redirect::back())
}

pub async fn public_show(Params(username): Params<String>) -> laravel::Result<Page> {
    let slug = username.trim().to_ascii_lowercase();
    let owner = User::query().filter(User::username.eq(&slug)).first_or_fail().await?;
    let owner_household_ids: Vec<Uuid> = user_households(&owner).await?.iter().map(|h| h.id).collect();

    let items = WishlistItem::query()
        .filter(
            WishlistItem::is_public.eq(true)
                & WishlistItem::household_id.is_in(owner_household_ids)
                & WishlistItem::status.eq(WishlistStatus::Planned)
                & (WishlistItem::assigned_to_id.eq(owner.id)
                    | (WishlistItem::assigned_to_id.is_null() & WishlistItem::added_by_id.eq(owner.id))),
        )
        .order_by(WishlistItem::position.asc())
        .get()
        .await?;

    let household_ids: HashSet<Uuid> = items.iter().map(|i| i.household_id).collect();
    let mut deps_by_item: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    let mut all_req_ids: HashSet<Uuid> = HashSet::new();

    for hid in &household_ids {
        let deps = WishlistItemDependency::query()
            .filter(WishlistItemDependency::household_id.eq(*hid))
            .get()
            .await?;
        for dep in deps {
            deps_by_item.entry(dep.item_id).or_default().push(dep.required_item_id);
            all_req_ids.insert(dep.required_item_id);
        }
    }

    let mut req_lookup: HashMap<Uuid, WishlistItem> = HashMap::new();
    for hid in &household_ids {
        if all_req_ids.is_empty() {
            break;
        }
        let household_items = WishlistItem::query()
            .filter(WishlistItem::household_id.eq(*hid))
            .get()
            .await?;
        for hi in household_items {
            if all_req_ids.contains(&hi.id) {
                req_lookup.insert(hi.id, hi);
            }
        }
    }

    let mut household_rates = HashMap::new();
    for hid in &household_ids {
        let base_currency = Household::find(*hid)
            .await?
            .map(|h| h.base_currency)
            .unwrap_or_else(|| "PLN".to_string());
        let rates = ExchangeRate::query()
            .filter(ExchangeRate::household_id.eq(*hid))
            .get()
            .await?;
        household_rates.insert(*hid, (base_currency, build_rate_map(&rates)));
    }

    let mut sortable_items: Vec<(i64, String, serde_json::Value)> = items
        .iter()
        .map(|i| {
            let required_items: Vec<serde_json::Value> = deps_by_item
                .get(&i.id)
                .into_iter()
                .flatten()
                .filter_map(|req_id| req_lookup.get(req_id))
                .filter(|req| req.status != WishlistStatus::Purchased)
                .map(|req| {
                    json!({
                        "id": req.id,
                        "name": req.name,
                        "is_public": req.is_public,
                    })
                })
                .collect();

            let line_minor = i.unit_price_minor.saturating_mul(i64::from(i.quantity.max(1)));
            let (base_currency, total_base_minor) = household_rates
                .get(&i.household_id)
                .map(|(base, rate_map)| (base, convert_minor(line_minor, &i.currency, base, rate_map)))
                .unwrap_or((&i.currency, line_minor));

            let dto = json!({
                "id": i.id,
                "name": i.name,
                "quantity": i.quantity,
                "unit_price_minor": i.unit_price_minor,
                "total_base_minor": total_base_minor,
                "base_currency": base_currency,
                "currency": i.currency,
                "url": i.url,
                "image_url": i.image_url,
                "notes": i.notes,
                "required_items": required_items,
            });

            (total_base_minor, i.name.to_lowercase(), dto)
        })
        .collect();

    sortable_items.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let public_items: Vec<serde_json::Value> = sortable_items.into_iter().map(|(_, _, dto)| dto).collect();

    Ok(inertia::render(
        "Wishlist/Public",
        props! {
            ownerName => owner.name,
            username => slug,
            items => public_items,
        },
    ))
}

async fn sync_item_dependencies(household_id: Uuid, item_id: Uuid, requested_ids: &[Uuid]) -> laravel::Result<()> {
    let valid_ids: HashSet<Uuid> = WishlistItem::query()
        .filter(WishlistItem::household_id.eq(household_id))
        .get()
        .await?
        .into_iter()
        .map(|i| i.id)
        .collect();

    let all_deps = WishlistItemDependency::query()
        .filter(WishlistItemDependency::household_id.eq(household_id))
        .get()
        .await?;

    // Build adjacency list of all other items to prevent circular dependencies
    let mut graph: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    let mut existing_for_item: Vec<WishlistItemDependency> = Vec::new();
    for dep in all_deps {
        if dep.item_id == item_id {
            existing_for_item.push(dep);
        } else {
            graph.entry(dep.item_id).or_default().push(dep.required_item_id);
        }
    }

    let mut sanitized: Vec<Uuid> = Vec::new();
    let mut seen: HashSet<Uuid> = HashSet::new();
    for &req_id in requested_ids {
        if req_id == item_id || !valid_ids.contains(&req_id) || !seen.insert(req_id) {
            continue;
        }
        if creates_cycle(item_id, req_id, &graph) {
            continue;
        }
        sanitized.push(req_id);
    }

    for dep in existing_for_item {
        dep.delete().await?;
    }

    for req_id in sanitized {
        create!(WishlistItemDependency {
            household_id,
            item_id,
            required_item_id: req_id,
        })
        .await?;
    }

    Ok(())
}

fn creates_cycle(item_id: Uuid, candidate_req_id: Uuid, graph: &HashMap<Uuid, Vec<Uuid>>) -> bool {
    let mut stack = vec![candidate_req_id];
    let mut visited: HashSet<Uuid> = HashSet::new();
    while let Some(curr) = stack.pop() {
        if curr == item_id {
            return true;
        }
        if visited.insert(curr)
            && let Some(neighbors) = graph.get(&curr)
        {
            stack.extend(neighbors.iter().copied());
        }
    }
    false
}
