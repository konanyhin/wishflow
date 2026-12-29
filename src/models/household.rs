use laravel::auth::policy;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum HouseholdRole {
    Owner,
    Member,
}

#[model]
pub struct Household {
    pub id: Uuid,
    pub name: String,
    #[default]
    pub base_currency: String,
    #[default]
    pub display_currency: String,
    #[default]
    pub secondary_currency: String,
    #[default]
    pub debt_minor: i64,
    pub invite_code: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub members: HasMany<HouseholdMember>,
}

#[model]
pub struct HouseholdMember {
    pub id: u64,
    pub household_id: Uuid,
    pub user_id: u64,
    #[default]
    pub role: HouseholdRole,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub household: BelongsTo<Household>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct HouseholdPolicy;

#[policy]
impl HouseholdPolicy {
    pub async fn view(user: &User, household: &Household) -> laravel::Result<bool> {
        HouseholdMember::query()
            .filter(HouseholdMember::household_id.eq(household.id) & HouseholdMember::user_id.eq(user.id))
            .exists()
            .await
    }

    pub async fn manage(user: &User, household: &Household) -> laravel::Result<bool> {
        HouseholdMember::query()
            .filter(
                HouseholdMember::household_id.eq(household.id)
                    & HouseholdMember::user_id.eq(user.id)
                    & HouseholdMember::role.eq(HouseholdRole::Owner),
            )
            .exists()
            .await
    }
}
