pub mod models;

use anyhow::Result;
use sqlx::{SqlitePool, Row};
use crate::arbitrage::ArbitrageOpportunity;

pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = SqlitePool::connect(database_url).await?;
        Ok(Self { pool })
    }

    pub async fn migrate(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS arbitrage_opportunities (
                id TEXT PRIMARY KEY,
                token_pair TEXT NOT NULL,
                buy_dex TEXT NOT NULL,
                sell_dex TEXT NOT NULL,
                buy_price REAL NOT NULL,
                sell_price REAL NOT NULL,
                price_difference_percent REAL NOT NULL,
                estimated_profit_usd REAL NOT NULL,
                trade_amount REAL NOT NULL,
                gas_cost_usd REAL NOT NULL,
                net_profit_usd REAL NOT NULL,
                timestamp TEXT NOT NULL
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn save_arbitrage_opportunity(&self, opportunity: &ArbitrageOpportunity) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO arbitrage_opportunities 
            (id, token_pair, buy_dex, sell_dex, buy_price, sell_price, 
             price_difference_percent, estimated_profit_usd, trade_amount, 
             gas_cost_usd, net_profit_usd, timestamp)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&opportunity.id)
        .bind(&opportunity.token_pair)
        .bind(&opportunity.buy_dex)
        .bind(&opportunity.sell_dex)
        .bind(opportunity.buy_price)
        .bind(opportunity.sell_price)
        .bind(opportunity.price_difference_percent)
        .bind(opportunity.estimated_profit_usd)
        .bind(opportunity.trade_amount)
        .bind(opportunity.gas_cost_usd)
        .bind(opportunity.net_profit_usd)
        .bind(opportunity.timestamp.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_recent_opportunities(&self, limit: i32) -> Result<Vec<ArbitrageOpportunity>> {
        let rows = sqlx::query(
            r#"
            SELECT * FROM arbitrage_opportunities 
            ORDER BY timestamp DESC 
            LIMIT ?
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        let mut opportunities = Vec::new();
        for row in rows {
            let timestamp_str: String = row.get::<String, _>("timestamp");
            let timestamp = chrono::DateTime::parse_from_rfc3339(&timestamp_str)?
                .with_timezone(&chrono::Utc);
            opportunities.push(ArbitrageOpportunity {
                id: row.get::<String, _>("id"),
                token_pair: row.get::<String, _>("token_pair"),
                buy_dex: row.get::<String, _>("buy_dex"),
                sell_dex: row.get::<String, _>("sell_dex"),
                buy_price: row.get::<f64, _>("buy_price"),
                sell_price: row.get::<f64, _>("sell_price"),
                price_difference_percent: row.get::<f64, _>("price_difference_percent"),
                estimated_profit_usd: row.get::<f64, _>("estimated_profit_usd"),
                trade_amount: row.get::<f64, _>("trade_amount"),
                gas_cost_usd: row.get::<f64, _>("gas_cost_usd"),
                net_profit_usd: row.get::<f64, _>("net_profit_usd"),
                timestamp,
            });
        }

        Ok(opportunities)
    }

    pub async fn get_total_opportunities(&self) -> Result<i64> {
        let row = sqlx::query("SELECT COUNT(*) as count FROM arbitrage_opportunities")
            .fetch_one(&self.pool)
            .await?;
        Ok(row.get::<i64, _>("count"))
    }

    pub async fn get_total_potential_profit(&self) -> Result<f64> {
        let row = sqlx::query("SELECT COALESCE(SUM(net_profit_usd), 0.0) as total FROM arbitrage_opportunities WHERE net_profit_usd > 0")
            .fetch_one(&self.pool)
            .await?;
        Ok(row.get::<f64, _>("total"))
    }
}
