use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::error::AppError;
use crate::state::AppState;

/// API-key authentication middleware (PRD FR-24, NFR-05).
///
/// Enabled only when `AGENT_API_KEYS` is non-empty; otherwise every request
/// passes (development mode). When enabled, all routes except `GET /health`
/// require a key supplied as `Authorization: Bearer <key>` or `X-API-Key: <key>`.
/// Keys are compared against the configured set and never logged.
pub async fn require_api_key(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    if state.api_keys.is_empty() {
        return Ok(next.run(req).await);
    }

    // Liveness probe stays open so orchestrators/dashboards can poll it.
    if req.uri().path() == "/health" {
        return Ok(next.run(req).await);
    }

    let presented = extract_key(&req);
    match presented {
        Some(key) if state.api_keys.iter().any(|k| k == &key) => Ok(next.run(req).await),
        _ => Err(AppError::Unauthorized(
            "missing or invalid API key (supply Authorization: Bearer <key> or X-API-Key)".into(),
        )),
    }
}

fn extract_key(req: &Request) -> Option<String> {
    let headers = req.headers();
    if let Some(v) = headers.get("x-api-key").and_then(|v| v.to_str().ok()) {
        return Some(v.trim().to_string());
    }
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|v| v.trim().to_string())
}
