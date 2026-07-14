use axum::extract::{Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::clients::ocloud_client::DeliveryResult;
use crate::error::AppError;
use crate::oran::schema::{EnergySavingConfig, TrafficSteeringConfig};
use crate::oran::store::{ConflictOutcome, FeedbackSnapshot};
use crate::state::AppState;

/// Response for an accepted O-RAN config.
#[derive(Debug, Serialize)]
pub struct IbnResult {
    pub intent_id: String,
    pub action: String,
    pub status: String,
    pub validation: String,
    pub delivery: DeliveryResult,
}

/// `POST /oran/traffic-steering` — validate a Traffic-Steering config (§8.1),
/// deliver it to the O-Cloud interface, and register it as active for TS↔ES
/// conflict resolution (PRD FR-08/FR-09).
pub async fn traffic_steering(
    State(state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<IbnResult>, AppError> {
    apply_traffic_steering(&state, body).await.map(Json)
}

/// Core Traffic-Steering logic, shared by `/oran/traffic-steering` and the
/// legacy `/v1/ibn/config` dispatcher.
pub async fn apply_traffic_steering(
    state: &AppState,
    body: serde_json::Value,
) -> Result<IbnResult, AppError> {
    let cfg: TrafficSteeringConfig = serde_json::from_value(body)
        .map_err(|e| AppError::SchemaValidation(format!("invalid TrafficSteeringConfig: {e}")))?;
    cfg.validate().map_err(AppError::SchemaValidation)?;

    info!(intent_id = %cfg.intent_id, cells = ?cfg.scope.cell_ids, "traffic-steering config validated");

    let payload = serde_json::to_value(&cfg)
        .map_err(|e| AppError::Internal(format!("re-serialize failed: {e}")))?;
    let delivery = state.ocloud.deliver("traffic-steering", &payload).await?;

    state.oran.record_traffic_steering(&cfg);

    Ok(IbnResult {
        intent_id: cfg.intent_id,
        action: "traffic_steering".to_string(),
        status: "accepted".to_string(),
        validation: "passed".to_string(),
        delivery,
    })
}

/// `POST /oran/energy-saving` — validate an Energy-Saving config (§8.2), run
/// deterministic TS↔ES conflict resolution, then deliver it (PRD FR-10).
pub async fn energy_saving(
    State(state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<IbnResult>, AppError> {
    apply_energy_saving(&state, body).await.map(Json)
}

/// Core Energy-Saving logic (validation + conflict resolution + delivery),
/// shared by `/oran/energy-saving` and the legacy `/v1/ibn/config` dispatcher.
pub async fn apply_energy_saving(
    state: &AppState,
    body: serde_json::Value,
) -> Result<IbnResult, AppError> {
    let cfg: EnergySavingConfig = serde_json::from_value(body)
        .map_err(|e| AppError::SchemaValidation(format!("invalid EnergySavingConfig: {e}")))?;
    cfg.validate().map_err(AppError::SchemaValidation)?;

    match state.oran.check_es_conflict(&cfg) {
        ConflictOutcome::Blocked { conflicting_intent, cell } => {
            warn!(
                intent_id = %cfg.intent_id,
                cell = %cell,
                conflicting_intent = %conflicting_intent,
                "energy-saving config blocked by active traffic-steering"
            );
            return Err(AppError::Conflict {
                message: format!(
                    "energy-saving on cell '{cell}' conflicts with active traffic-steering; \
                     provide policy.min_service_guarantee or issue an operator_override"
                ),
                conflicting_intent: Some(conflicting_intent),
            });
        }
        ConflictOutcome::Clear => {}
    }

    info!(intent_id = %cfg.intent_id, "energy-saving config validated (no conflict)");

    let payload = serde_json::to_value(&cfg)
        .map_err(|e| AppError::Internal(format!("re-serialize failed: {e}")))?;
    let delivery = state.ocloud.deliver("energy-saving", &payload).await?;

    state.oran.record_energy_saving(&cfg);

    Ok(IbnResult {
        intent_id: cfg.intent_id,
        action: "energy_saving".to_string(),
        status: "accepted".to_string(),
        validation: "passed".to_string(),
        delivery,
    })
}

#[derive(Debug, Deserialize)]
pub struct FeedbackQuery {
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    20
}

/// `GET /oran/feedback` — simulated O-Cloud feedback and rolling IBN
/// decision-accuracy for the applied configs (PRD FR-12).
pub async fn feedback(
    State(state): State<AppState>,
    Query(q): Query<FeedbackQuery>,
) -> Json<FeedbackSnapshot> {
    Json(state.oran.feedback_snapshot(q.limit.clamp(1, 200)))
}

// =============================================================================
// xApp / rApp interface stubs (Week 3 — PRD FR-08)
// =============================================================================

use crate::oran::models::{
    RAppPolicyRequest, RAppPolicyResponse, RAppStatus, XAppControlRequest,
    XAppControlResponse, XAppStatus,
};

/// `POST /oran/xapp/control` — accept a Near-RT RIC control request (E2
/// interface stub). Validates the payload and returns a stub acknowledgement.
/// Real E2 protocol bridging is out of scope (PRD non-goal).
pub async fn xapp_control(
    State(_state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<XAppControlResponse>, AppError> {
    let req: XAppControlRequest = serde_json::from_value(body)
        .map_err(|e| AppError::SchemaValidation(format!("invalid XAppControlRequest: {e}")))?;
    req.validate().map_err(AppError::SchemaValidation)?;

    info!(
        intent_id = %req.intent_id,
        xapp_id = %req.xapp_id,
        service_model = ?req.service_model,
        cells = ?req.scope.cell_ids,
        "xApp control request accepted (stub)"
    );

    Ok(Json(XAppControlResponse {
        intent_id: req.intent_id,
        xapp_id: req.xapp_id,
        status: XAppStatus::Accepted,
        message: "stub: control request logged, no E2 dispatch yet".into(),
    }))
}

/// `POST /oran/rapp/policy` — accept a Non-RT RIC policy request (A1
/// interface stub). Validates the payload and returns a stub acknowledgement.
/// Real A1 policy enforcement is out of scope (PRD non-goal).
pub async fn rapp_policy(
    State(_state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<RAppPolicyResponse>, AppError> {
    let req: RAppPolicyRequest = serde_json::from_value(body)
        .map_err(|e| AppError::SchemaValidation(format!("invalid RAppPolicyRequest: {e}")))?;
    req.validate().map_err(AppError::SchemaValidation)?;

    let policy_id = uuid::Uuid::new_v4().to_string();

    info!(
        intent_id = %req.intent_id,
        rapp_id = %req.rapp_id,
        policy_type = ?req.policy_type,
        policy_id = %policy_id,
        "rApp policy request accepted (stub)"
    );

    Ok(Json(RAppPolicyResponse {
        intent_id: req.intent_id,
        rapp_id: req.rapp_id,
        policy_id,
        status: RAppStatus::Enforced,
        message: "stub: policy registered, no A1 dispatch yet".into(),
    }))
}

