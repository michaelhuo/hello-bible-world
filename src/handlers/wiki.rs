use axum::{
    extract::Query,
    response::Json,
};
use serde::Deserialize;

use crate::models::WikiResponse;

#[derive(Debug, Deserialize)]
pub struct WikiParams {
    pub q: String,
    pub p: Option<i32>,
}

pub async fn search_wiki(
    Query(params): Query<WikiParams>,
) -> Result<Json<WikiResponse>, axum::response::Response> {
    // TODO: Implement wiki search logic
    // This is a placeholder that matches the FastAPI structure
    
    Ok(Json(WikiResponse {
        success: true,
        data: Some(format!("Wiki search for: {}", params.q)),
        error: None,
        query: Some(params.q),
    }))
}
