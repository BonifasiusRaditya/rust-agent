use axum::extract::State;
use axum::Json;
use serde::Deserialize;

use crate::error::AppError;
use crate::routes::oran::{apply_energy_saving, apply_traffic_steering, IbnResult};
use crate::state::AppState;

/// Legacy generic IBN request: `{ intent_id, action, parameters }`. Kept for
/// backward compatibility with the Week 2 scaffold; new clients should call the
/// dedicated `/oran/*` routes.
#[derive(Debug, Deserialize)]
pub struct IbnConfigRequest {
    pub intent_id: String,
    pub action: String,
    pub parameters: serde_json::Value,
}

/// `POST /v1/ibn/config` — dispatch a generic IBN intent to the typed
/// Traffic-Steering / Energy-Saving pipelines. The `parameters` object is
/// merged with `intent_id` and `action` into a full §8 config before dispatch.
pub async fn receive_intent(
    State(state): State<AppState>,
    Json(req): Json<IbnConfigRequest>,
) -> Result<Json<IbnResult>, AppError> {
    let mut config = req.parameters;
    let obj = config
        .as_object_mut()
        .ok_or_else(|| AppError::BadRequest("parameters must be a JSON object".into()))?;
    obj.entry("intent_id")
        .or_insert(serde_json::Value::String(req.intent_id.clone()));
    obj.insert(
        "action".to_string(),
        serde_json::Value::String(req.action.clone()),
    );

    match req.action.as_str() {
        "traffic_steering" => apply_traffic_steering(&state, config).await.map(Json),
        "energy_saving" => apply_energy_saving(&state, config).await.map(Json),
        other => Err(AppError::BadRequest(format!(
            "unknown IBN action '{other}' (expected 'traffic_steering' or 'energy_saving')"
        ))),
    }
}
