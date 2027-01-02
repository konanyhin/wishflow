use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WishlistPriority {
    MustHave,
    Optional,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WishlistStatus {
    Planned,
    Purchased,
    Archived,
}

#[model]
pub struct WishlistGroup {
    pub id: Uuid,
    pub household_id: Uuid,
    pub name: String,
    #[default]
    pub priority: WishlistPriority,
    pub target_date: Option<Date>,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "group_id")]
    pub items: HasMany<WishlistItem>,
}

#[model]
pub struct WishlistItem {
    pub id: Uuid,
    pub household_id: Uuid,
    pub group_id: Uuid,
    pub added_by_id: u64,
    pub assigned_to_id: Option<u64>,
    pub name: String,
    #[default]
    pub quantity: i32,
    #[default]
    pub unit_price_minor: i64,
    #[default]
    pub currency: String,
    pub url: Option<String>,
    pub image_url: Option<String>,
    #[default]
    pub status: WishlistStatus,
    #[default]
    pub is_public: bool,
    #[default]
    pub position: i32,
    pub notes: Option<String>,
    pub purchased_at: Option<Timestamp>,
    pub deducted_account_id: Option<Uuid>,
    pub deducted_minor: Option<i64>,
    pub deducted_currency: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "group_id")]
    pub group: BelongsTo<WishlistGroup>,
    #[belongs_to(foreign_key = "added_by_id")]
    pub added_by: BelongsTo<User>,
    #[belongs_to(foreign_key = "assigned_to_id")]
    pub assigned_to: BelongsTo<Option<User>>,
}

#[model]
pub struct WishlistItemDependency {
    pub id: u64,
    pub household_id: Uuid,
    pub item_id: Uuid,
    pub required_item_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
