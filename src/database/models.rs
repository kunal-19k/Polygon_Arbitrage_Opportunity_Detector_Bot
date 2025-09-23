

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArbitrageRecord {
    pub id: String,
    pub token_pair: String,
    pub buy_dex: String,
    pub sell_dex: String,
    pub buy_price: f64,
    pub sell_price: f64,
    pub price_difference_percent: f64,
    pub estimated_profit_usd: f64,
    pub trade_amount: f64,
    pub gas_cost_usd: f64,
    pub net_profit_usd: f64,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DashboardStats {
    pub total_opportunities: i64,
    pub total_potential_profit: f64,
    pub recent_opportunities: Vec<crate::arbitrage::ArbitrageOpportunity>,
}

