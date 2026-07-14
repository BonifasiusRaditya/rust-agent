use serde::{Deserialize, Serialize};

/// Typed models of the O-RAN Traffic-Steering (TS) and Energy-Saving (ES)
/// configs defined in PRD §8. Deserialization enforces the required fields and
/// enum domains for free; [`TrafficSteeringConfig::validate`] /
/// [`EnergySavingConfig::validate`] add the numeric-range and `minItems`
/// constraints the schema mandates. Anything that fails is rejected before it
/// can reach the O-Cloud interface (NFR-07).

fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339()
}

// -----------------------------------------------------------------------------
// Shared enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssuedBy {
    #[serde(rename = "nemotron-120b")]
    Nemotron120b,
    #[serde(rename = "gpt-oss")]
    GptOss,
    OperatorOverride,
}

// -----------------------------------------------------------------------------
// Traffic Steering (§8.1)
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficSteeringConfig {
    pub intent_id: String,
    pub action: TsAction,
    pub scope: TsScope,
    pub policy: TsPolicy,
    pub issued_by: IssuedBy,
    #[serde(default)]
    pub confidence: Option<f64>,
    #[serde(default = "now_rfc3339")]
    pub timestamp: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TsAction {
    TrafficSteering,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TsScope {
    pub cell_ids: Vec<String>,
    #[serde(default)]
    pub slice_id: Option<String>,
    #[serde(default)]
    pub ue_group: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TsPolicy {
    pub objective: TsObjective,
    #[serde(default)]
    pub target_cell: Option<String>,
    #[serde(default)]
    pub traffic_ratio: Option<f64>,
    #[serde(default)]
    pub priority_class: Option<String>,
    #[serde(default)]
    pub duration_seconds: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TsObjective {
    LoadBalance,
    QosPriority,
    Offload,
    LatencyMin,
}

impl TrafficSteeringConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.scope.cell_ids.is_empty() {
            return Err("scope.cell_ids must contain at least one cell id".into());
        }
        if let Some(r) = self.policy.traffic_ratio {
            if !(0.0..=1.0).contains(&r) {
                return Err(format!("policy.traffic_ratio must be in [0,1], got {r}"));
            }
        }
        if let Some(d) = self.policy.duration_seconds {
            if d < 1 {
                return Err("policy.duration_seconds must be >= 1".into());
            }
        }
        validate_confidence(self.confidence)?;
        Ok(())
    }
}

// -----------------------------------------------------------------------------
// Energy Saving (§8.2)
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnergySavingConfig {
    pub intent_id: String,
    pub action: EsAction,
    pub scope: EsScope,
    pub policy: EsPolicy,
    pub issued_by: IssuedBy,
    #[serde(default)]
    pub confidence: Option<f64>,
    #[serde(default = "now_rfc3339")]
    pub timestamp: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EsAction {
    EnergySaving,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsScope {
    pub targets: Vec<EsTarget>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsTarget {
    pub target_type: EsTargetType,
    pub target_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EsTargetType {
    Cell,
    Server,
    OCloudNode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsPolicy {
    pub mode: EsMode,
    #[serde(default)]
    pub activation_condition: Option<String>,
    #[serde(default)]
    pub wakeup_condition: Option<String>,
    #[serde(default)]
    pub max_duration_seconds: Option<i64>,
    /// Constraint the TS↔ES conflict resolver checks against active TS policies.
    #[serde(default)]
    pub min_service_guarantee: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EsMode {
    Sleep,
    PowerDown,
    CpuFreqScale,
    CarrierShutdown,
}

impl EnergySavingConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.scope.targets.is_empty() {
            return Err("scope.targets must contain at least one target".into());
        }
        if let Some(d) = self.policy.max_duration_seconds {
            if d < 1 {
                return Err("policy.max_duration_seconds must be >= 1".into());
            }
        }
        validate_confidence(self.confidence)?;
        Ok(())
    }

    /// Cell ids affected by this ES config (targets whose type is `cell`).
    pub fn affected_cells(&self) -> Vec<String> {
        self.scope
            .targets
            .iter()
            .filter(|t| t.target_type == EsTargetType::Cell)
            .map(|t| t.target_id.clone())
            .collect()
    }
}

fn validate_confidence(c: Option<f64>) -> Result<(), String> {
    if let Some(c) = c {
        if !(0.0..=1.0).contains(&c) {
            return Err(format!("confidence must be in [0,1], got {c}"));
        }
    }
    Ok(())
}
