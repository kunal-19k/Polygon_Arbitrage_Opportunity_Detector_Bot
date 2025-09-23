use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};

use crate::database::{Database, models::DashboardStats};
use crate::arbitrage::ArbitrageOpportunity;
use crate::rpc::DexClient;

#[derive(Deserialize)]
pub struct OpportunityQuery {
    limit: Option<i32>,
}

pub async fn get_opportunities(
    Query(params): Query<OpportunityQuery>,
    State(database): State<Arc<Database>>,
) -> Result<Json<Vec<ArbitrageOpportunity>>, StatusCode> {
    let limit = params.limit.unwrap_or(50);
    let opportunities = database.get_recent_opportunities(limit).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(opportunities))
}

pub async fn get_stats(
    State(database): State<Arc<Database>>,
) -> Result<Json<DashboardStats>, StatusCode> {
    let total_opportunities = database.get_total_opportunities().await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let total_potential_profit = database.get_total_potential_profit().await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let recent_opportunities = database.get_recent_opportunities(10).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let stats = DashboardStats {
        total_opportunities,
        total_potential_profit,
        recent_opportunities,
    };

    Ok(Json(stats))
}

// Replace this:
// let rpc_client = RpcClient::new(&config.polygon_rpc_url)?;
// With this (if needed):
let dex_client = DexClient::new(provider, dex_config);
