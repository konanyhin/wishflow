use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AccountType {
    Bank,
    Cash,
    Piggybank,
    Investment,
}

#[model]
pub struct SavingsAccount {
    pub id: Uuid,
    pub household_id: Uuid,
    pub name: String,
    #[default]
    pub currency: String,
    #[default]
    pub balance_minor: i64,
    #[default]
    pub account_type: AccountType,
    #[default]
    pub include_in_total: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
