use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;
use axum::Json;

use crate::metrics::MetricsSnapshot;
use crate::state::AppState;

/// `GET /metrics` — latency/failure counters for stress-test reporting and the
/// Week 6 dashboard (PRD FR-22, NFR-09).
pub async fn get_metrics(State(state): State<AppState>) -> Json<MetricsSnapshot> {
    Json(state.metrics.snapshot())
}

/// Middleware that times every request and records it into [`Metrics`].
/// A 5xx response counts as a failure (used for the stress-test failure rate).
pub async fn track_metrics(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    let start = std::time::Instant::now();
    let response = next.run(req).await;
    let elapsed_ms = start.elapsed().as_millis() as u64;
    let failure = response.status().is_server_error();
    state.metrics.record(&path, elapsed_ms, failure);
    response
}
