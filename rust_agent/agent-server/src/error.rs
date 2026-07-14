use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// Structured error body returned as JSON to every API caller.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: ErrorDetail,
}

#[derive(Debug, Serialize)]
pub struct ErrorDetail {
    pub code: String,
    pub message: String,
    /// Optional machine-readable detail (e.g. the failing schema field, or a
    /// conflicting intent id) that clients can act on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<serde_json::Value>,
}

/// Application-level error type. Every variant maps to a deterministic HTTP
/// response with a structured JSON body — no panics on I/O or network paths.
#[derive(Debug)]
pub enum AppError {
    /// vLLM endpoint unreachable (connection refused, DNS failure, ...).
    VllmConnectionError(String),
    /// vLLM request timed out.
    VllmTimeout(String),
    /// vLLM returned a non-2xx response.
    VllmApiError { status: StatusCode, body: String },
    /// Request body validation failed (generic).
    BadRequest(String),
    /// O-RAN config failed JSON-schema validation (§8). Carries the reason.
    SchemaValidation(String),
    /// TS↔ES conflict could not be resolved. Carries the conflicting intent id.
    Conflict { message: String, conflicting_intent: Option<String> },
    /// Delivery to the O-Cloud interface failed.
    OCloudError(String),
    /// Authentication/authorization failure.
    Unauthorized(String),
    /// Catch-all internal error.
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message, detail) = match self {
            AppError::VllmConnectionError(msg) => (
                StatusCode::BAD_GATEWAY,
                "VLLM_CONNECTION_ERROR".to_string(),
                format!("Failed to connect to vLLM endpoint: {msg}"),
                None,
            ),
            AppError::VllmTimeout(msg) => (
                StatusCode::GATEWAY_TIMEOUT,
                "VLLM_TIMEOUT".to_string(),
                format!("vLLM request timed out: {msg}"),
                None,
            ),
            AppError::VllmApiError { status, body } => (
                StatusCode::BAD_GATEWAY,
                format!("VLLM_API_ERROR_{}", status.as_u16()),
                format!("vLLM returned {status}: {body}"),
                None,
            ),
            AppError::BadRequest(msg) => {
                (StatusCode::BAD_REQUEST, "BAD_REQUEST".to_string(), msg, None)
            }
            AppError::SchemaValidation(msg) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "SCHEMA_VALIDATION_ERROR".to_string(),
                msg,
                None,
            ),
            AppError::Conflict { message, conflicting_intent } => (
                StatusCode::CONFLICT,
                "IBN_CONFLICT".to_string(),
                message,
                conflicting_intent.map(|id| serde_json::json!({ "conflicting_intent_id": id })),
            ),
            AppError::OCloudError(msg) => (
                StatusCode::BAD_GATEWAY,
                "OCLOUD_ERROR".to_string(),
                format!("O-Cloud delivery failed: {msg}"),
                None,
            ),
            AppError::Unauthorized(msg) => (
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED".to_string(),
                msg,
                None,
            ),
            AppError::Internal(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR".to_string(),
                msg,
                None,
            ),
        };

        let body = ErrorResponse {
            error: ErrorDetail { code, message, detail },
        };
        (status, axum::Json(body)).into_response()
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::VllmConnectionError(msg) => write!(f, "vLLM connection error: {msg}"),
            AppError::VllmTimeout(msg) => write!(f, "vLLM timeout: {msg}"),
            AppError::VllmApiError { status, body } => write!(f, "vLLM API error ({status}): {body}"),
            AppError::BadRequest(msg) => write!(f, "bad request: {msg}"),
            AppError::SchemaValidation(msg) => write!(f, "schema validation error: {msg}"),
            AppError::Conflict { message, .. } => write!(f, "conflict: {message}"),
            AppError::OCloudError(msg) => write!(f, "o-cloud error: {msg}"),
            AppError::Unauthorized(msg) => write!(f, "unauthorized: {msg}"),
            AppError::Internal(msg) => write!(f, "internal error: {msg}"),
        }
    }
}
