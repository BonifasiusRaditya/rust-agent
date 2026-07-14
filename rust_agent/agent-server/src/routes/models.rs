use axum::extract::State;
use axum::Json;

use crate::models::{ModelInfo, ModelsResponse};
use crate::state::AppState;

/// `GET /v1/models` — enumerate every registered vLLM backend (PRD FR-03).
pub async fn list_models(State(state): State<AppState>) -> Json<ModelsResponse> {
    let models = state
        .registry
        .clients()
        .map(|c| ModelInfo {
            name: c.model_name().to_string(),
            alias: c.alias().to_string(),
            role: c.role().to_string(),
            endpoint: c.base_url().to_string(),
            status: "configured".to_string(),
            timeout_secs: c.timeout_secs(),
        })
        .collect();

    Json(ModelsResponse {
        default: state.default_backend.clone(),
        models,
    })
}
