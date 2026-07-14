use axum::extract::State;
use axum::Json;
use serde::Serialize;
use tracing::info;

use crate::error::AppError;
use crate::finance::FinanceEntry;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct FinanceLogResponse {
    pub status: String,
    pub entry: FinanceEntry,
}

#[derive(Debug, Serialize)]
pub struct FinanceListResponse {
    pub count: usize,
    pub entries: Vec<FinanceEntry>,
}

/// `POST /tools/finance-log` — persist a finance-log entry (PRD FR-18, §8.4).
/// Backs the OpenClaw admin/finance tool.
pub async fn create_entry(
    State(state): State<AppState>,
    Json(entry): Json<FinanceEntry>,
) -> Result<Json<FinanceLogResponse>, AppError> {
    let stored = state.finance.append(entry)?;
    info!(entry_id = ?stored.entry_id, amount = stored.amount, "finance entry recorded");
    Ok(Json(FinanceLogResponse {
        status: "recorded".to_string(),
        entry: stored,
    }))
}

/// `GET /tools/finance-log` — read back all persisted finance entries.
pub async fn list_entries(
    State(state): State<AppState>,
) -> Result<Json<FinanceListResponse>, AppError> {
    let entries = state.finance.list()?;
    Ok(Json(FinanceListResponse {
        count: entries.len(),
        entries,
    }))
}
