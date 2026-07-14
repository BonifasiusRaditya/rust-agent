use std::sync::Arc;

use fastembed::TextEmbedding;
use tokio::sync::Mutex;

use crate::clients::ocloud_client::OCloudClient;
use crate::clients::registry::BackendRegistry;
use crate::finance::FinanceStore;
use crate::metrics::Metrics;
use crate::oran::store::OranStore;

/// Application state shared across all request handlers via Axum's `State`
/// extractor. Constructed once at startup and wrapped in `Arc`.
pub struct SharedState {
    /// Multi-backend vLLM registry (Nemotron / Gemma / GPT-OSS), health-aware.
    pub registry: BackendRegistry,
    /// Local embedding model (all-MiniLM-L6-v2). `Mutex` because
    /// `TextEmbedding::embed` needs `&mut self`.
    pub embedder: Mutex<TextEmbedding>,
    /// Delivers validated O-RAN configs to the O-Cloud interface (or mock).
    pub ocloud: OCloudClient,
    /// Active-TS + feedback state for conflict resolution and accuracy logging.
    pub oran: OranStore,
    /// File-backed finance-log persistence.
    pub finance: FinanceStore,
    /// Latency/failure counters for `/metrics`.
    pub metrics: Metrics,
    /// Accepted API keys (empty = auth disabled).
    pub api_keys: Vec<String>,
    /// Alias of the default backend, echoed by `/v1/models`.
    pub default_backend: String,
}

/// Handlers receive `State(state): State<AppState>`.
pub type AppState = Arc<SharedState>;
