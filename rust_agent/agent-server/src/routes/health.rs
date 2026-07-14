use axum::extract::State;
use axum::Json;
use chrono::Utc;

use crate::models::HealthResponse;
use crate::state::AppState;

/// `GET /health` — aggregate + per-backend liveness (PRD FR-03, NFR-03).
///
/// Probes every registered vLLM backend concurrently. Overall status is `ok`
/// when at least one backend is healthy, `degraded` otherwise. Always returns
/// 200 so the endpoint itself stays a reliable liveness signal.
pub async fn health_check(State(state): State<AppState>) -> Json<HealthResponse> {
    let backends = state.registry.health().await;
    let any_healthy = backends.iter().any(|b| b.status == "healthy");

    Json(HealthResponse {
        status: if any_healthy { "ok" } else { "degraded" }.to_string(),
        timestamp: Utc::now().to_rfc3339(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        backends,
    })
}
