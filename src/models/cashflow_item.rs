use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CashflowKind {
    Income,
    Expense,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CashflowFrequency {
    Monthly,
    Yearly,
    Weekly,
}

#[model]
pub struct CashflowItem {
    pub id: Uuid,
    pub household_id: Uuid,
    pub created_by_id: u64,
    pub kind: CashflowKind,
    pub name: String,
    #[default]
    pub amount_minor: i64,
    #[default]
    pub currency: String,
    #[default]
    pub frequency: CashflowFrequency,
    pub category: Option<String>,
    #[default]
    pub is_active: bool,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
