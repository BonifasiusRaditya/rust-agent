use std::collections::HashMap;

use futures_util::future::join_all;
use serde::Serialize;

use crate::clients::vllm_client::VllmClient;
use crate::config::AppConfig;
use crate::error::AppError;

/// Static, health-aware registry of vLLM backends keyed by routing alias.
///
/// Routing rules (see PRD Flow C):
/// - an explicit alias (`nemotron-120b`) or exact upstream model id resolves
///   directly;
/// - an unknown/absent selector falls back to the configured default backend.
pub struct BackendRegistry {
    by_alias: HashMap<String, VllmClient>,
    /// Registration order, preserved for stable `/v1/models` output.
    order: Vec<String>,
    default_alias: String,
}

impl BackendRegistry {
    pub fn from_config(config: &AppConfig) -> Result<Self, AppError> {
        let mut by_alias = HashMap::new();
        let mut order = Vec::new();
        for b in &config.backends {
            let client = VllmClient::new(b)?;
            order.push(b.alias.clone());
            by_alias.insert(b.alias.clone(), client);
        }
        Ok(Self {
            by_alias,
            order,
            default_alias: config.default_backend.clone(),
        })
    }

    pub fn default_client(&self) -> &VllmClient {
        self.by_alias
            .get(&self.default_alias)
            .expect("default backend always registered")
    }

    /// Resolve a client for a client-supplied selector (alias or model id).
    /// `None` or an unknown selector yields the default backend.
    pub fn resolve(&self, selector: Option<&str>) -> &VllmClient {
        match selector {
            None => self.default_client(),
            Some(sel) => self
                .by_alias
                .get(sel)
                .or_else(|| self.by_alias.values().find(|c| c.model_name() == sel))
                .unwrap_or_else(|| self.default_client()),
        }
    }

    pub fn clients(&self) -> impl Iterator<Item = &VllmClient> {
        self.order.iter().filter_map(move |a| self.by_alias.get(a))
    }

    /// Probe every backend concurrently and return per-backend health.
    pub async fn health(&self) -> Vec<BackendHealth> {
        let probes = self.clients().map(|c| async move {
            let healthy = c.probe().await;
            BackendHealth {
                alias: c.alias().to_string(),
                model: c.model_name().to_string(),
                endpoint: c.base_url().to_string(),
                role: c.role().to_string(),
                status: if healthy { "healthy" } else { "unreachable" }.to_string(),
            }
        });
        join_all(probes).await
    }
}

/// Health of a single backend, surfaced by `GET /health`.
#[derive(Debug, Serialize)]
pub struct BackendHealth {
    pub alias: String,
    pub model: String,
    pub endpoint: String,
    pub role: String,
    pub status: String,
}
