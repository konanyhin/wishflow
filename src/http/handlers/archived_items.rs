use laravel::db;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{User, WishlistItem, WishlistStatus};
use crate::services::finance::record_activity;
use crate::services::household::{ChosenHousehold, resolve_current_household};

/// Only planned items can be archived. A purchased one goes back to planned first, which returns its money.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let item = change_status(household.id, id, WishlistStatus::Planned, WishlistStatus::Archived).await?;

    record_activity(
        household.id,
        user.id,
        "item.archived",
        format!("Archived \"{}\"", item.name),
    )
    .await;
    inertia::flash("toast", json!({ "color": "neutral", "title": "Item archived" }))?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    chosen: ChosenHousehold,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let household = resolve_current_household(&chosen, &user).await?;
    let item = change_status(household.id, id, WishlistStatus::Archived, WishlistStatus::Planned).await?;

    record_activity(
        household.id,
        user.id,
        "item.restored",
        format!("Restored \"{}\"", item.name),
    )
    .await;
    inertia::flash("toast", json!({ "color": "success", "title": "Item restored" }))?;

    Ok(Redirect::back())
}

async fn change_status(
    household_id: Uuid,
    id: Uuid,
    from: WishlistStatus,
    to: WishlistStatus,
) -> laravel::Result<WishlistItem> {
    db::transaction(async |_| {
        let mut item = WishlistItem::query()
            .filter(
                WishlistItem::id.eq(id) & WishlistItem::household_id.eq(household_id) & WishlistItem::status.eq(from),
            )
            .lock_for_update()
            .first_or_fail()
            .await?;
        update!(item { status: to }).await?;

        Ok(item)
    })
    .await
}
