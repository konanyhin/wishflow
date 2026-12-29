use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct ExchangeRate {
    pub id: u64,
    pub household_id: Uuid,
    pub base_currency: String,
    pub quote_currency: String,
    pub rate: Decimal,
    #[default]
    pub is_manual: bool,
    pub fetched_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
