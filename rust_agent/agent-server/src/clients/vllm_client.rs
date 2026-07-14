use std::time::Duration;

use reqwest::Client;
use tracing::{debug, error, warn};

use crate::config::BackendConfig;
use crate::error::AppError;
use crate::models::{ChatMessage, OpenAIChatCompletionRequest, OpenAIChatCompletionResponse};

/// Typed HTTP client for one vLLM OpenAI-compatible backend.
///
/// Owns a connection-pooling `reqwest::Client` (kept alive for the process,
/// so keep-alive sockets are reused across requests). All failure modes map to
/// structured [`AppError`] variants — connection refused, timeout, non-2xx.
#[derive(Debug, Clone)]
pub struct VllmClient {
    http: Client,
    alias: String,
    base_url: String,
    api_key: Option<String>,
    model_name: String,
    timeout_secs: u64,
    role: String,
}

impl VllmClient {
    pub fn new(cfg: &BackendConfig) -> Result<Self, AppError> {
        let http = Client::builder()
            .timeout(Duration::from_secs(cfg.timeout_secs))
            .pool_idle_timeout(Duration::from_secs(90))
            .pool_max_idle_per_host(16)
            .build()
            .map_err(|e| AppError::Internal(format!("failed to build HTTP client: {e}")))?;

        Ok(Self {
            http,
            alias: cfg.alias.clone(),
            base_url: cfg.base_url.clone(),
            api_key: cfg.api_key.clone(),
            model_name: cfg.model_name.clone(),
            timeout_secs: cfg.timeout_secs,
            role: cfg.role.clone(),
        })
    }

    pub fn alias(&self) -> &str {
        &self.alias
    }
    pub fn model_name(&self) -> &str {
        &self.model_name
    }
    pub fn base_url(&self) -> &str {
        &self.base_url
    }
    pub fn timeout_secs(&self) -> u64 {
        self.timeout_secs
    }
    pub fn role(&self) -> &str {
        &self.role
    }

    fn auth(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.api_key {
            Some(key) => req.header("Authorization", format!("Bearer {key}")),
            None => req,
        }
    }

    fn map_send_err(&self, e: reqwest::Error) -> AppError {
        if e.is_timeout() {
            warn!(backend = %self.alias, error = %e, "vLLM request timed out");
            AppError::VllmTimeout(e.to_string())
        } else if e.is_connect() {
            error!(backend = %self.alias, error = %e, "failed to connect to vLLM");
            AppError::VllmConnectionError(e.to_string())
        } else {
            error!(backend = %self.alias, error = %e, "vLLM request failed");
            AppError::VllmConnectionError(e.to_string())
        }
    }

    /// Buffered (non-streaming) chat completion used by the friendly `/v1/chat`
    /// wrapper and by internal callers (IBN decision replay, etc.).
    pub async fn chat_completion(
        &self,
        messages: Vec<ChatMessage>,
        temperature: Option<f32>,
        max_tokens: Option<u32>,
    ) -> Result<OpenAIChatCompletionResponse, AppError> {
        let url = format!("{}/chat/completions", self.base_url);
        let body = OpenAIChatCompletionRequest {
            model: self.model_name.clone(),
            messages,
            temperature,
            max_tokens,
            top_p: None,
            stream: None,
        };

        debug!(backend = %self.alias, url = %url, "sending buffered chat completion");
        let resp = self
            .auth(self.http.post(&url).json(&body))
            .send()
            .await
            .map_err(|e| self.map_send_err(e))?;

        let resp = self.check_status(resp).await?;
        resp.json::<OpenAIChatCompletionResponse>()
            .await
            .map_err(|e| AppError::Internal(format!("failed to parse vLLM response: {e}")))
    }

    /// Transparent OpenAI-compatible proxy. The caller passes a raw JSON body
    /// (already routed to this backend, with `model` rewritten to this
    /// backend's model id). Returns the upstream `reqwest::Response` so the
    /// route layer can stream it (SSE) or buffer it, unchanged.
    pub async fn proxy_completions(
        &self,
        mut body: serde_json::Value,
    ) -> Result<reqwest::Response, AppError> {
        if let Some(obj) = body.as_object_mut() {
            obj.insert(
                "model".to_string(),
                serde_json::Value::String(self.model_name.clone()),
            );
        }
        let url = format!("{}/chat/completions", self.base_url);
        debug!(backend = %self.alias, url = %url, "proxying chat completion");

        let resp = self
            .auth(self.http.post(&url).json(&body))
            .send()
            .await
            .map_err(|e| self.map_send_err(e))?;

        self.check_status(resp).await
    }

    /// Lightweight liveness probe: `GET {base_url}/models` with a short timeout.
    pub async fn probe(&self) -> bool {
        let url = format!("{}/models", self.base_url);
        let fut = self
            .auth(self.http.get(&url))
            .timeout(Duration::from_secs(5))
            .send();
        matches!(fut.await, Ok(r) if r.status().is_success())
    }

    async fn check_status(&self, resp: reqwest::Response) -> Result<reqwest::Response, AppError> {
        let status = resp.status();
        if status.is_success() {
            return Ok(resp);
        }
        let body = resp
            .text()
            .await
            .unwrap_or_else(|_| "<failed to read body>".to_string());
        error!(backend = %self.alias, status = %status, body = %body, "vLLM non-success status");
        Err(AppError::VllmApiError {
            status: axum::http::StatusCode::from_u16(status.as_u16())
                .unwrap_or(axum::http::StatusCode::BAD_GATEWAY),
            body,
        })
    }
}
