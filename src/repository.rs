use std::convert::Infallible;

use axum::extract::FromRequestParts;
use sqlx::PgPool;
use crate::models::{Asset, UserRecord, Transaction, PortfolioAsset};
use crate::{
    app::AppState,
    models::{Asset, UserRecord},
};

pub struct Repository {
    db: PgPool,
}

impl Repository {
    pub async fn list_assets(&self) -> sqlx::Result<Vec<Asset>> {
        sqlx::query_as!(
            Asset,
            "SELECT id, name, unit_value
             FROM assets;"
        )
        .fetch_all(&self.db)
        .await
    }

    pub async fn create_asset(&self, name: String, unit_value: f64) -> sqlx::Result<Asset> {
        sqlx::query_as!(
            Asset,
            "INSERT INTO assets (name, unit_value)
             VALUES ($1, $2)
             RETURNING id, name, unit_value;",
            name,
            unit_value
        )
        .fetch_one(&self.db)
        .await
    }

    pub async fn update_asset(
        &self,
        asset_id: i64,
        name: Option<String>,
        unit_value: Option<f64>,
    ) -> sqlx::Result<Option<Asset>> {
        sqlx::query_as!(
            Asset,
            "UPDATE assets
             SET name=COALESCE($2, name),
                 unit_value=COALESCE($3, unit_value)
             WHERE id=$1
             RETURNING id, name, unit_value;",
            asset_id,
            name,
            unit_value
        )
        .fetch_optional(&self.db)
        .await
    }

    pub async fn add_user(&self, username: &str, password_hash: &str) -> sqlx::Result<UserRecord> {
        sqlx::query_as!(
            UserRecord,
            "INSERT INTO users (username, password_hash)
             VALUES ($1, $2)
             RETURNING id, username, password_hash;",
            username,
            password_hash,
        )
        .fetch_one(&self.db)
        .await
    }

    pub async fn get_user_by_name(&self, username: &str) -> sqlx::Result<Option<UserRecord>> {
        sqlx::query_as!(
            UserRecord,
            "SELECT id, username, password_hash
             FROM users
             WHERE username = $1;",
            username
        )
        .fetch_optional(&self.db)
        .await
    }
}


    pub async fn list_transactions(&self, user_id: uuid::Uuid) -> sqlx::Result<Vec<Transaction>> {
        sqlx::query_as!(
            Transaction,
            "SELECT id, user_id, asset_id, quantity, price, transaction_type, created_at
             FROM transactions
             WHERE user_id = $1
             ORDER BY created_at DESC;",
            user_id
        )
        .fetch_all(&self.db)
        .await
    }

    pub async fn create_transaction(
        &self,
        user_id: uuid::Uuid,
        asset_id: uuid::Uuid,
        quantity: f64,
        price: f64,
        transaction_type: &str,
    ) -> sqlx::Result<Transaction> {
        sqlx::query_as!(
            Transaction,
            "INSERT INTO transactions (user_id, asset_id, quantity, price, transaction_type)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING id, user_id, asset_id, quantity, price, transaction_type, created_at;",
            user_id,
            asset_id,
            quantity,
            price,
            transaction_type
        )
        .fetch_one(&self.db)
        .await
    }

    pub async fn get_portfolio(&self, user_id: uuid::Uuid) -> sqlx::Result<Vec<PortfolioAsset>> {
        // Esta query precisa ajustar baseada no esquema que definimos anteriormente
        // Como o Rust é estrito, garantir que os nomes das colunas batem com PortfolioAsset
        sqlx::query_as!(
            PortfolioAsset,
            "SELECT 
                a.name as "asset_name!",
                SUM(t.quantity) as "quantity!",
                AVG(t.price) as "average_price!",
                (SUM(t.quantity) * MAX(a.unit_value)) as "current_value!"
             FROM transactions t
             JOIN assets a ON t.asset_id = a.id
             WHERE t.user_id = $1
             GROUP BY a.name;",
            user_id
        )
        .fetch_all(&self.db)
        .await
    }
impl FromRequestParts<AppState> for Repository {
    type Rejection = Infallible;

    async fn from_request_parts(
        _parts: &mut axum::http::request::Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        Ok(Self {
            db: state.db.clone(),
        })
    }
}

#[cfg(test)]
impl From<PgPool> for Repository {
    fn from(db: PgPool) -> Self {
        Self { db }
    }
}
