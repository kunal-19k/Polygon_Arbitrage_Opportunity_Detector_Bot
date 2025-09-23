use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use tracing::{info, warn, error};

use crate::blockchain::{DexClient, PriceQuote};
use crate::config::AppConfig;
use crate::database::Database;
use crate::arbitrage::profit_calculator::ProfitCalculator;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArbitrageOpportunity {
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
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

pub struct ArbitrageDetector {
    config: AppConfig,
    database: Arc<Database>,
    rpc_client: RpcClient,
    dex_clients: Vec<DexClient>,
    profit_calculator: ProfitCalculator,
}

impl ArbitrageDetector {
    pub async fn new(config: AppConfig, database: Arc<Database>) -> Result<Self> {
        let rpc_client = RpcClient::new(&config.polygon_rpc_url)?;
        let provider = rpc_client.provider();
        
        let mut dex_clients = Vec::new();
        for (_, dex_config) in &config.dexes {
            dex_clients.push(DexClient::new(provider.clone(), dex_config.clone()));
        }
        
        let profit_calculator = ProfitCalculator::new(
            config.gas_cost_estimate_usd,
            config.min_profit_threshold_usd,
        );
        
        Ok(Self {
            config,
            database,
            rpc_client,
            dex_clients,
            profit_calculator,
        })
    }

    pub async fn run(&self) {
        info!("Starting arbitrage detection loop");
        
        loop {
            if let Err(e) = self.detect_opportunities().await {
                error!("Error during detection: {}", e);
            }
            
            sleep(Duration::from_secs(self.config.detection_interval_seconds)).await;
        }
    }

    async fn detect_opportunities(&self) -> Result<()> {
        info!("Scanning for arbitrage opportunities...");
        
        let token_pairs = vec![
            ("WETH", "USDC"),
            ("WBTC", "USDC"),
        ];
        
        for (token_a, token_b) in token_pairs {
            if let Err(e) = self.check_token_pair(token_a, token_b).await {
                warn!("Error checking {}/{}: {}", token_a, token_b, e);
            }
        }
        
        Ok(())
    }

    async fn check_token_pair(&self, token_a: &str, token_b: &str) -> Result<()> {
        let mut quotes = Vec::new();
        
        // Fetch quotes from all DEXes
        for dex_client in &self.dex_clients {
            match dex_client.get_price_quote(token_a, token_b, self.config.trade_amount_eth).await {
                Ok(quote) => quotes.push(quote),
                Err(e) => warn!("Failed to get quote from {}: {}", dex_client.name(), e),
            }
        }
        
        if quotes.len() < 2 {
            return Ok(()); // Need at least 2 quotes for arbitrage
        }
        
        // Find best buy and sell opportunities
        self.find_arbitrage_opportunities(&quotes).await?;
        
        Ok(())
    }

    async fn find_arbitrage_opportunities(&self, quotes: &[PriceQuote]) -> Result<()> {
        for i in 0..quotes.len() {
            for j in 0..quotes.len() {
                if i == j { continue; }
                
                let buy_quote = &quotes[i];
                let sell_quote = &quotes[j];
                
                if let Some(opportunity) = self.calculate_arbitrage_opportunity(buy_quote, sell_quote) {
                    if opportunity.net_profit_usd >= self.config.min_profit_threshold_usd {
                        info!("Found arbitrage opportunity: {} -> {}, Net profit: ${:.2}", 
                              opportunity.buy_dex, opportunity.sell_dex, opportunity.net_profit_usd);
                        
                        self.database.save_arbitrage_opportunity(&opportunity).await?;
                    }
                }
            }
        }
        
        Ok(())
    }

    fn calculate_arbitrage_opportunity(
        &self,
        buy_quote: &PriceQuote,
        sell_quote: &PriceQuote,
    ) -> Option<ArbitrageOpportunity> {
        // Buy low, sell high
        if buy_quote.price >= sell_quote.price {
            return None;
        }
        
        let price_difference_percent = ((sell_quote.price - buy_quote.price) / buy_quote.price) * 100.0;
        let gross_profit = (sell_quote.price - buy_quote.price) * buy_quote.amount_in;
        let net_profit = self.profit_calculator.calculate_net_profit(gross_profit);
        
        Some(ArbitrageOpportunity {
            id: uuid::Uuid::new_v4().to_string(),
            token_pair: buy_quote.token_pair.clone(),
            buy_dex: buy_quote.dex_name.clone(),
            sell_dex: sell_quote.dex_name.clone(),
            buy_price: buy_quote.price,
            sell_price: sell_quote.price,
            price_difference_percent,
            estimated_profit_usd: gross_profit,
            trade_amount: buy_quote.amount_in,
            gas_cost_usd: self.config.gas_cost_estimate_usd,
            net_profit_usd: net_profit,
            timestamp: chrono::Utc::now(),
        })
    }
}
