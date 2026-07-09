use serde::Serialize;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Serialize, Clone)]
pub struct Asset {
    pub id: uuid::Uuid,
    pub name: String,
    pub unit_value: f64,
}

#[derive(Serialize, Clone)]
pub struct UserRecord {
    pub id: uuid::Uuid,
    pub username: String,
    pub password_hash: String,
}

#[derive(Serialize, Clone)]
pub struct Transaction {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub asset_id: uuid::Uuid,
    pub quantity: f64,
    pub price: f64,
    pub transaction_type: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Clone)]
pub struct PortfolioAsset {
    pub asset_name: String,
    pub quantity: f64,
    pub average_price: f64,
    pub current_value: f64,
}
