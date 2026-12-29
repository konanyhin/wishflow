use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct ActivityLog {
    pub id: u64,
    pub household_id: Uuid,
    pub user_id: u64,
    pub action: String,
    pub summary: String,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
