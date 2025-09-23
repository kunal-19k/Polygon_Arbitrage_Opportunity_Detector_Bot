pub mod config;
pub mod blockchain;
pub mod arbitrage;
pub mod database;
pub mod web;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub polygon_rpc_url: String,
    pub database_url: String,
    pub web_server_port: u16,
    pub detection_interval_seconds: u64,
    pub min_profit_threshold_usd: f64,
    pub trade_amount_eth: f64,
    pub gas_cost_estimate_usd: f64,
    pub dexes: HashMap<String, DexConfig>,
    pub tokens: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DexConfig {
    pub name: String,
    pub router_address: String,
    pub factory_address: String,
}

impl AppConfig {
    pub fn load(path: &str) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: AppConfig = toml::from_str(&content)?;
        Ok(config)
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut dexes = HashMap::new();
        dexes.insert("quickswap".to_string(), DexConfig {
            name: "QuickSwap".to_string(),
            router_address: "0xa5E0829CaCEd8fFDD4De3c43696c57F7D7A678ff".to_string(),
            factory_address: "0x5757371414417b8C6CAad45bAeF941aBc7d3Ab32".to_string(),
        });
        dexes.insert("sushiswap".to_string(), DexConfig {
            name: "SushiSwap".to_string(),
            router_address: "0x1b02dA8Cb0d097eB8D57A175b88c7D8b47997506".to_string(),
            factory_address: "0xc35DADB65012eC5796536bD9864eD8773aBc74C4".to_string(),
        });

        let mut tokens = HashMap::new();
        tokens.insert("WETH".to_string(), "0x7ceB23fD6bC0adD59E62ac25578270cFf1b9f619".to_string());
        tokens.insert("USDC".to_string(), "0x2791Bca1f2de4661ED88A30C99A7a9449Aa84174".to_string());
        tokens.insert("WBTC".to_string(), "0x1bfd67037b42Cf2047067bd4F2C47D9BfD6".to_string());

        Self {
            polygon_rpc_url: "https://polygon-rpc.com".to_string(),
            database_url: "sqlite:./arbitrage.db".to_string(),
            web_server_port: 8080,
            detection_interval_seconds: 30,
            min_profit_threshold_usd: 10.0,
            trade_amount_eth: 1.0,
            gas_cost_estimate_usd: 2.0,
            dexes,
            tokens,
        }
    }
}
