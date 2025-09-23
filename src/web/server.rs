use anyhow::Result;
use axum::{
    routing::get,
    Router,
};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
};

use crate::config::AppConfig;
use crate::database::Database;
use crate::web::handlers;

pub struct WebServer {
    database: Arc<Database>,
    config: AppConfig,
}

impl WebServer {
    pub fn new(database: Arc<Database>, config: AppConfig) -> Self {
        Self { database, config }
    }

    pub async fn start(&self) -> Result<()> {
        let app = Router::new()
            .route("/api/opportunities", get(handlers::get_opportunities))
            .route("/api/stats", get(handlers::get_stats))
            .nest_service("/", ServeDir::new("static").not_found_service(ServeFile::new("static/index.html")))
            .layer(
                ServiceBuilder::new()
                    .layer(CorsLayer::permissive())
            )
            .with_state(self.database.clone());

        let addr = format!("0.0.0.0:{}", self.config.web_server_port);
        let listener = tokio::net::TcpListener::bind(&addr).await?;

        tracing::info!("Web server starting on http://{}", addr);

        axum::serve(listener, app).await?;

        Ok(())
    }
}
