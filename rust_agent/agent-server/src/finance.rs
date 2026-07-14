use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

/// Append-only, file-backed persistence for the admin/finance logging tool
/// (PRD FR-18, §8.4). Entries are stored as JSON Lines so the file is both
/// human-readable and trivially parseable. Writes are serialized behind a
/// mutex; the file lives under a user-space path (no root required).
pub struct FinanceStore {
    path: PathBuf,
    write_lock: Mutex<()>,
}

/// A finance-log entry (PRD §8.4). `entry_id`, `date` and `source` are filled
/// in server-side when omitted by the caller.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinanceEntry {
    #[serde(default)]
    pub entry_id: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
    pub category: String,
    pub description: String,
    pub amount: f64,
    #[serde(default = "default_currency")]
    pub currency: String,
    #[serde(default)]
    pub recorded_by: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub linked_asset_tag: Option<String>,
}

fn default_currency() -> String {
    "TWD".to_string()
}

impl FinanceStore {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            write_lock: Mutex::new(()),
        }
    }

    /// Append an entry, filling in server-side defaults. Returns the stored
    /// entry (with generated id/date).
    pub fn append(&self, mut entry: FinanceEntry) -> Result<FinanceEntry, AppError> {
        if entry.category.trim().is_empty() {
            return Err(AppError::BadRequest("category cannot be empty".into()));
        }
        if entry.description.trim().is_empty() {
            return Err(AppError::BadRequest("description cannot be empty".into()));
        }
        entry
            .entry_id
            .get_or_insert_with(|| Uuid::new_v4().to_string());
        entry
            .date
            .get_or_insert_with(|| chrono::Utc::now().format("%Y-%m-%d").to_string());
        entry.source.get_or_insert_with(|| "text".to_string());

        let line = serde_json::to_string(&entry)
            .map_err(|e| AppError::Internal(format!("failed to serialize finance entry: {e}")))?;

        let _guard = self.write_lock.lock().unwrap();
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| AppError::Internal(format!("failed to create data dir: {e}")))?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|e| AppError::Internal(format!("failed to open finance log: {e}")))?;
        writeln!(file, "{line}")
            .map_err(|e| AppError::Internal(format!("failed to write finance log: {e}")))?;
        Ok(entry)
    }

    /// Read back all entries (most recent last). Returns an empty vec if the
    /// log does not exist yet.
    pub fn list(&self) -> Result<Vec<FinanceEntry>, AppError> {
        let file = match fs::File::open(&self.path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(AppError::Internal(format!("failed to open finance log: {e}"))),
        };
        let mut out = Vec::new();
        for line in BufReader::new(file).lines() {
            let line = line.map_err(|e| AppError::Internal(format!("read error: {e}")))?;
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(entry) = serde_json::from_str::<FinanceEntry>(&line) {
                out.push(entry);
            }
        }
        Ok(out)
    }
}
