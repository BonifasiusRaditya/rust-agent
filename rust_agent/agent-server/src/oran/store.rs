use std::collections::VecDeque;
use std::sync::Mutex;

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use serde_json::json;

use crate::oran::schema::{
    EnergySavingConfig, IssuedBy, TrafficSteeringConfig, TsObjective,
};

const MAX_ACTIVE_TS: usize = 256;
const MAX_FEEDBACK: usize = 512;

/// In-memory O-RAN state: the set of currently-active Traffic-Steering configs
/// (used for TS↔ES conflict resolution, PRD §8.2) and a rolling log of
/// simulated O-Cloud feedback (used for IBN decision-accuracy logging, FR-12).
pub struct OranStore {
    active_ts: Mutex<VecDeque<ActiveTs>>,
    feedback: Mutex<VecDeque<FeedbackRecord>>,
}

struct ActiveTs {
    intent_id: String,
    cell_ids: Vec<String>,
    expires_at: Option<DateTime<Utc>>,
}

/// One simulated O-Cloud feedback record.
#[derive(Debug, Clone, Serialize)]
pub struct FeedbackRecord {
    pub intent_id: String,
    pub action: String,
    /// Synthetic KPI deltas (e.g. `load_delta`, `energy_delta`).
    pub kpi_delta: serde_json::Value,
    /// Whether the applied config moved KPIs in the intended direction.
    pub intended_direction: bool,
    pub issued_by: String,
    pub timestamp: String,
}

/// Aggregate view returned by `GET /oran/feedback`.
#[derive(Debug, Serialize)]
pub struct FeedbackSnapshot {
    pub total_decisions: usize,
    pub intended_direction_count: usize,
    /// Share of decisions that moved KPIs the intended way (decision accuracy).
    pub decision_accuracy: f64,
    pub recent: Vec<FeedbackRecord>,
}

/// Result of the TS↔ES conflict check.
pub enum ConflictOutcome {
    Clear,
    /// Blocked: ES targets an actively-steered cell without a service guarantee.
    Blocked { conflicting_intent: String, cell: String },
}

impl OranStore {
    pub fn new() -> Self {
        Self {
            active_ts: Mutex::new(VecDeque::new()),
            feedback: Mutex::new(VecDeque::new()),
        }
    }

    /// Register a TS config as active and log its simulated feedback.
    pub fn record_traffic_steering(&self, cfg: &TrafficSteeringConfig) {
        let expires_at = cfg
            .policy
            .duration_seconds
            .map(|d| Utc::now() + Duration::seconds(d.max(1)));

        {
            let mut active = self.active_ts.lock().unwrap();
            active.push_back(ActiveTs {
                intent_id: cfg.intent_id.clone(),
                cell_ids: cfg.scope.cell_ids.clone(),
                expires_at,
            });
            while active.len() > MAX_ACTIVE_TS {
                active.pop_front();
            }
        }

        let (kpi, intended) = simulate_ts_feedback(cfg);
        self.push_feedback(FeedbackRecord {
            intent_id: cfg.intent_id.clone(),
            action: "traffic_steering".to_string(),
            kpi_delta: kpi,
            intended_direction: intended,
            issued_by: issued_by_str(cfg.issued_by),
            timestamp: Utc::now().to_rfc3339(),
        });
    }

    /// Log simulated feedback for an accepted ES config.
    pub fn record_energy_saving(&self, cfg: &EnergySavingConfig) {
        let (kpi, intended) = simulate_es_feedback(cfg);
        self.push_feedback(FeedbackRecord {
            intent_id: cfg.intent_id.clone(),
            action: "energy_saving".to_string(),
            kpi_delta: kpi,
            intended_direction: intended,
            issued_by: issued_by_str(cfg.issued_by),
            timestamp: Utc::now().to_rfc3339(),
        });
    }

    /// Deterministic TS↔ES conflict resolution (PRD §8.2). An ES config that
    /// targets a cell under an active TS config is blocked unless it carries a
    /// `min_service_guarantee`. Operator overrides bypass the check (Week 6 Thu
    /// rule-based override).
    pub fn check_es_conflict(&self, cfg: &EnergySavingConfig) -> ConflictOutcome {
        if cfg.issued_by == IssuedBy::OperatorOverride {
            return ConflictOutcome::Clear;
        }
        if cfg.policy.min_service_guarantee.is_some() {
            return ConflictOutcome::Clear;
        }

        let affected = cfg.affected_cells();
        if affected.is_empty() {
            return ConflictOutcome::Clear;
        }

        let now = Utc::now();
        let active = self.active_ts.lock().unwrap();
        for ts in active.iter() {
            if ts.expires_at.map(|e| e <= now).unwrap_or(false) {
                continue;
            }
            for cell in &affected {
                if ts.cell_ids.contains(cell) {
                    return ConflictOutcome::Blocked {
                        conflicting_intent: ts.intent_id.clone(),
                        cell: cell.clone(),
                    };
                }
            }
        }
        ConflictOutcome::Clear
    }

    pub fn feedback_snapshot(&self, limit: usize) -> FeedbackSnapshot {
        let feedback = self.feedback.lock().unwrap();
        let total = feedback.len();
        let intended = feedback.iter().filter(|r| r.intended_direction).count();
        let recent = feedback
            .iter()
            .rev()
            .take(limit)
            .cloned()
            .collect::<Vec<_>>();
        FeedbackSnapshot {
            total_decisions: total,
            intended_direction_count: intended,
            decision_accuracy: if total == 0 {
                0.0
            } else {
                intended as f64 / total as f64
            },
            recent,
        }
    }

    fn push_feedback(&self, record: FeedbackRecord) {
        let mut feedback = self.feedback.lock().unwrap();
        feedback.push_back(record);
        while feedback.len() > MAX_FEEDBACK {
            feedback.pop_front();
        }
    }
}

impl Default for OranStore {
    fn default() -> Self {
        Self::new()
    }
}

fn issued_by_str(i: IssuedBy) -> String {
    match i {
        IssuedBy::Nemotron120b => "nemotron-120b",
        IssuedBy::GptOss => "gpt-oss",
        IssuedBy::OperatorOverride => "operator_override",
    }
    .to_string()
}

/// Synthetic KPI response to a TS config: steering load away from congested
/// cells is modelled as a load reduction (intended direction).
fn simulate_ts_feedback(cfg: &TrafficSteeringConfig) -> (serde_json::Value, bool) {
    let ratio = cfg.policy.traffic_ratio.unwrap_or(0.3);
    match cfg.policy.objective {
        TsObjective::LoadBalance | TsObjective::Offload => {
            (json!({ "load_delta_pct": -(ratio * 100.0).round() }), true)
        }
        TsObjective::LatencyMin => (json!({ "latency_delta_ms": -12.0 }), true),
        TsObjective::QosPriority => (json!({ "qos_satisfaction_delta_pct": 8.0 }), true),
    }
}

/// Synthetic KPI response to an ES config: powering down/idling targets is
/// modelled as an energy reduction (intended direction).
fn simulate_es_feedback(cfg: &EnergySavingConfig) -> (serde_json::Value, bool) {
    let n = cfg.scope.targets.len() as f64;
    (json!({ "energy_delta_pct": -(6.0 * n).min(60.0) }), true)
}
