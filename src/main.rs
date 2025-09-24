use anyhow::Result;
use clap::Parser;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use tracing::{info, error};

mod config;
mod blockchain;
mod arbitrage;
mod database;
mod web;

use config::AppConfig;
use arbitrage::detector::ArbitrageDetector;
use database::Database;
use web::server::WebServer;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[arg(short, long, default_value = "config/config.toml")]
    config: String,
    
    #[arg(short, long)]
    web_only: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    
    // Load configuration
    let config = AppConfig::load(&cli.config)?;
    info!("Loaded configuration from {}", cli.config);
    
    // Initialize database
    let database = Arc::new(Database::new(&config.database_url).await?);
    database.migrate().await?;
    info!("Database initialized");
    
    // Start web server
    let web_server = WebServer::new(database.clone(), config.clone());
    let server_handle = tokio::spawn(async move {
        if let Err(e) = web_server.start().await {
            error!("Web server error: {}", e);
        }
    });
    
    if !cli.web_only {
        // Initialize arbitrage detector
        let detector = ArbitrageDetector::new(config, database).await?;
        info!("Arbitrage detector initialized");
        
        // Start detection loop
        let detection_handle = tokio::spawn(async move {
            detector.run().await;
        });  
        // Wait for both tasks
        tokio::try_join!(server_handle, detection_handle)?;
    } else {
        server_handle.await?;
    }
    
    Ok(())
}

      