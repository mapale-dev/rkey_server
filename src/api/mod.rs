use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};

use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(get_rkey))
        .route("/rkey", get(get_rkey).post(get_rkey))
        .route("/health", get(health))
        .with_state(state)
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, "ok")
}

async fn get_rkey(State(state): State<AppState>) -> impl IntoResponse {
    let guard = state.latest.read().await;
    match guard.clone() {
        Some(v) => (StatusCode::OK, Json(v)).into_response(),
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({
                "error": "rkey not ready"
            })),
        )
            .into_response(),
    }
}
