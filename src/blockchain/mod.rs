pub mod rpc_client;
pub mod dex_client;

// pub use rpc_client::RpcClient;
// pub use dex_client::{DexClient, PriceQuote};

use anyhow::Result;
use ethers::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::config::DexConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceQuote {
    pub dex_name: String,
    pub token_pair: String,
    pub price: f64,
    pub amount_in: f64,
    pub amount_out: f64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

pub struct DexClient {
    provider: Arc<Provider<Http>>,
    config: DexConfig,
}

impl DexClient {
    pub fn new(provider: Arc<Provider<Http>>, config: DexConfig) -> Self {
        Self { provider, config }
    }

    pub async fn get_price_quote(
        &self,
        token_a: &str,
        token_b: &str,
        amount_in: f64,
    ) -> Result<PriceQuote> {
        // Simulate price fetching for now
        // In a real implementation, you would interact with the DEX router contract
        let simulated_price = self.simulate_price(token_a, token_b).await?;
        let amount_out = amount_in * simulated_price;

        Ok(PriceQuote {
            dex_name: self.config.name.clone(),
            token_pair: format!("{}/{}", token_a, token_b),
            price: simulated_price,
            amount_in,
            amount_out,
            timestamp: chrono::Utc::now(),
        })
    }

    async fn simulate_price(&self, _token_a: &str, _token_b: &str) -> Result<f64> {
        // Simulate realistic price variations for demonstration
        // In production, this would call the actual DEX contract
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        
        let mut hasher = DefaultHasher::new();
        self.config.name.hash(&mut hasher);
        let base_modifier = (hasher.finish() % 100) as f64 / 10000.0;
        
        // Simulate WETH/USDC price around $2000 with small variations
        let base_price = 2000.0 + base_modifier;
        let time_modifier = (chrono::Utc::now().timestamp() % 100) as f64 / 1000.0;
        
        Ok(base_price + time_modifier)
    }

    pub fn name(&self) -> &str {
        &self.config.name
    }
}
