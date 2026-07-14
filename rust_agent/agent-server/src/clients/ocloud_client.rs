use std::time::Duration;

use reqwest::Client;
use serde::Serialize;
use tracing::{info, warn};

use crate::config::AppConfig;
use crate::error::AppError;

/// HTTP client that delivers validated O-RAN JSON configs to the O-Cloud
/// interface stub (PRD FR-11). When no `OCLOUD_BASE_URL` is configured it falls
/// back to a built-in mock so the end-to-end path works without Pogi's endpoint
/// (PRD risk R4 fallback).
#[derive(Debug, Clone)]
pub struct OCloudClient {
    http: Client,
    base_url: Option<String>,
}

/// Outcome of delivering a config to the O-Cloud interface.
#[derive(Debug, Serialize)]
pub struct DeliveryResult {
    /// `delivered` (real endpoint) or `mock_accepted` (no endpoint configured).
    pub outcome: String,
    /// Upstream HTTP status, when a real endpoint was used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream_status: Option<u16>,
    pub endpoint: String,
}

impl OCloudClient {
    pub fn new(config: &AppConfig) -> Result<Self, AppError> {
        let http = Client::builder()
            .timeout(Duration::from_secs(config.ocloud_timeout_secs))
            .build()
            .map_err(|e| AppError::Internal(format!("failed to build O-Cloud client: {e}")))?;
        Ok(Self {
            http,
            base_url: config.ocloud_base_url.clone(),
        })
    }

    /// Deliver a config payload for the given action (`traffic-steering` or
    /// `energy-saving`) to the O-Cloud interface, or mock-accept it.
    pub async fn deliver(
        &self,
        action_path: &str,
        payload: &serde_json::Value,
    ) -> Result<DeliveryResult, AppError> {
        match &self.base_url {
            None => {
                info!(action = %action_path, "O-Cloud endpoint not configured — mock-accepting config");
                Ok(DeliveryResult {
                    outcome: "mock_accepted".to_string(),
                    upstream_status: None,
                    endpoint: format!("mock:/oran/{action_path}"),
                })
            }
            Some(base) => {
                let url = format!("{base}/{action_path}");
                info!(url = %url, "delivering config to O-Cloud interface");
                let resp = self
                    .http
                    .post(&url)
                    .json(payload)
                    .send()
                    .await
                    .map_err(|e| AppError::OCloudError(e.to_string()))?;
                let status = resp.status();
                if !status.is_success() {
                    let body = resp.text().await.unwrap_or_default();
                    warn!(status = %status, body = %body, "O-Cloud returned non-success");
                    return Err(AppError::OCloudError(format!("{status}: {body}")));
                }
                Ok(DeliveryResult {
                    outcome: "delivered".to_string(),
                    upstream_status: Some(status.as_u16()),
                    endpoint: url,
                })
            }
        }
    }
}
