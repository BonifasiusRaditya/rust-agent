use axum::body::Body;
use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::Response;
use axum::Json;
use tracing::info;

use crate::error::AppError;
use crate::routes::ibn_intent::handle_ts_intent;
use crate::state::AppState;

/// `POST /v1/chat/completions` — transparent, OpenAI-compatible proxy to the
/// selected vLLM backend (PRD §5.2). This is the endpoint OpenClaw points at as
/// its LLM gateway. The request body is forwarded verbatim (with `model`
/// rewritten to the resolved backend's upstream id); `stream: true` triggers an
/// SSE passthrough for near-RT loops and interactive UX (NFR-01).
pub async fn chat_completions(
    State(state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<Response, AppError> {
    let selector = body.get("model").and_then(|m| m.as_str());
    let stream = body.get("stream").and_then(|s| s.as_bool()).unwrap_or(false);
    let client = state.registry.resolve(selector);

    // Extract the last user message to check for TS intents
    if let Some(messages) = body.get("messages").and_then(|m| m.as_array()) {
        if let Some(last) = messages.last() {
            if let Some(role) = last.get("role").and_then(|r| r.as_str()) {
                if role == "user" {
                    if let Some(content) = last.get("content").and_then(|c| c.as_str()) {
                        let content_lower = content.to_lowercase();
                        // Simple heuristic for Traffic Steering intent
                        if (content_lower.contains("traffic") || content_lower.contains("steer") || content_lower.contains("prioritize"))
                            && content_lower.contains("cell") {
                            return handle_ts_intent(state.clone(), client, content.to_string(), stream).await;
                        }
                    }
                }
            }
        }
    }

    info!(backend = %client.alias(), stream, "proxying /v1/chat/completions");

    let upstream = client.proxy_completions(body).await?;

    if stream {
        // Pass the upstream SSE byte stream straight through, unbuffered.
        let response = Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/event-stream")
            .header(header::CACHE_CONTROL, "no-cache")
            .body(Body::from_stream(upstream.bytes_stream()))
            .map_err(|e| AppError::Internal(format!("failed to build stream response: {e}")))?;
        Ok(response)
    } else {
        let bytes = upstream
            .bytes()
            .await
            .map_err(|e| AppError::Internal(format!("failed to read upstream body: {e}")))?;
        let response = Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(bytes))
            .map_err(|e| AppError::Internal(format!("failed to build response: {e}")))?;
        Ok(response)
    }
}
