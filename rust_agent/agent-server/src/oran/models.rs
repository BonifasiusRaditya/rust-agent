use serde::{Deserialize, Serialize};

/// E2 control request forwarded from OpenClaw → Rust → xApp stub.
/// Maps to Near-RT RIC actions: handover, PRB adjustment, QoS enforcement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XAppControlRequest {
    pub intent_id: String,
    pub xapp_id: String,
    /// E2SM action type (e.g. "e2sm-rc", "e2sm-kpm", "e2sm-mho").
    pub service_model: E2ServiceModel,
    /// Target cells or UEs for this control action.
    pub scope: XAppScope,
    /// Action-specific parameters (content varies by service_model).
    pub parameters: serde_json::Value,
    #[serde(default)]
    pub priority: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum E2ServiceModel {
    /// RAN Control: adjust handover margins, trigger load balancing.
    E2smRc,
    /// KPI Monitoring: request PRB usage, active UE count reports.
    E2smKpm,
    /// Mobility Handover Optimization.
    E2smMho,
    /// Network Interface monitoring.
    E2smNi,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XAppScope {
    pub cell_ids: Vec<String>,
    #[serde(default)]
    pub ue_ids: Option<Vec<String>>,
}

/// Acknowledgement returned after an xApp control request is accepted.
#[derive(Debug, Serialize)]
pub struct XAppControlResponse {
    pub intent_id: String,
    pub xapp_id: String,
    pub status: XAppStatus,
    pub message: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)] // Queued/Rejected reserved for real E2 dispatch
pub enum XAppStatus {
    Accepted,
    Queued,
    Rejected,
}

// =============================================================================
// rApp models (Non-RT RIC, A1 interface — >1s policy guidance)
// =============================================================================

/// A1 policy request forwarded from OpenClaw → Rust → rApp stub.
/// Maps to Non-RT RIC actions: policy guidance, ML model lifecycle, long-horizon
/// optimization directives.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RAppPolicyRequest {
    pub intent_id: String,
    pub rapp_id: String,
    pub policy_type: A1PolicyType,
    /// Human-readable description of the policy objective.
    pub description: String,
    /// Policy-specific configuration payload.
    pub policy_data: serde_json::Value,
    /// Optional TTL in seconds; policy expires after this duration.
    #[serde(default)]
    pub ttl_seconds: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum A1PolicyType {
    /// Traffic steering policy guidance to Near-RT RIC.
    TrafficSteeringGuidance,
    /// QoS target enforcement policy.
    QosTarget,
    /// ML model deployment/update directive.
    MlModelLifecycle,
    /// Network slicing resource allocation policy.
    SliceAssurance,
}

/// Acknowledgement returned after an rApp policy request is accepted.
#[derive(Debug, Serialize)]
pub struct RAppPolicyResponse {
    pub intent_id: String,
    pub rapp_id: String,
    pub policy_id: String,
    pub status: RAppStatus,
    pub message: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)] // Pending/Rejected reserved for real A1 dispatch
pub enum RAppStatus {
    Enforced,
    Pending,
    Rejected,
}

// =============================================================================
// Validation
// =============================================================================

impl XAppControlRequest {
    /// Validates scope and priority constraints.
    pub fn validate(&self) -> Result<(), String> {
        if self.scope.cell_ids.is_empty() {
            return Err("scope.cell_ids must contain at least one cell".into());
        }
        if let Some(p) = self.priority {
            if p > 15 {
                return Err(format!("priority must be 0–15, got {p}"));
            }
        }
        Ok(())
    }
}

impl RAppPolicyRequest {
    /// Validates required fields and TTL bounds.
    pub fn validate(&self) -> Result<(), String> {
        if self.description.trim().is_empty() {
            return Err("description must not be empty".into());
        }
        if let Some(ttl) = self.ttl_seconds {
            if ttl == 0 {
                return Err("ttl_seconds must be > 0".into());
            }
        }
        Ok(())
    }
}
