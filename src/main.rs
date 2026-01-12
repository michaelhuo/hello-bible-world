use axum::{
    response::Json,
    routing::{get, post},
    Router,
};
use sqlx::Any;
use sqlx::Pool;
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

mod config;
mod database;
mod handlers;
mod models;
mod utils;

use config::Settings;

#[derive(Clone)]
pub struct AppState {
    pub db: Pool<Any>,
    pub config: Settings,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("hello_bible_world=debug,tower_http=debug")
        .init();

    // Load environment variables
    dotenv::dotenv().ok();

    // Load configuration
    let config = Settings::new()?;
    tracing::info!("Configuration loaded: environment={}", config.environment);

    // Initialize database connection pool
    let db_type = database::get_database_type(&config.database_url)?;
    tracing::info!("Detected database type: {}", db_type.as_str());
    
    let db_pool = database::create_pool(&config.database_url).await?;
    tracing::info!("Database connection pool created for {}", db_type.as_str());

    // Create application state
    let app_state = AppState {
        db: db_pool,
        config,
    };

    // Build router
    let app = create_router(app_state);

    // Start server
    let addr: SocketAddr = "0.0.0.0:8000".parse()?;
    tracing::info!("Server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .nest("/v1/api", create_api_router())
        .layer(CorsLayer::permissive())
        .with_state(state)
}

fn create_api_router() -> Router<AppState> {
    Router::new()
        .route("/search", get(handlers::search::search_verses))
        .route("/wiki", get(handlers::wiki::search_wiki))
        .route("/like", post(handlers::like::like_verse))
}

async fn root() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": "BibleEngine API (Rust)",
        "version": "1.0.0",
        "docs": "/docs",
        "endpoints": {
            "search": "/v1/api/search",
            "wiki": "/v1/api/wiki",
            "like": "/v1/api/like"
        }
    }))
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy"
    }))
}
