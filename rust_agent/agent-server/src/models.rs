use serde::{Deserialize, Serialize};

// =============================================================================
// Friendly chat API (POST /v1/chat)
// =============================================================================

/// Request body for the friendly `POST /v1/chat` wrapper. Either `prompt`
/// (single-turn) or `messages` (multi-turn, OpenAI shape) must be supplied.
#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub messages: Option<Vec<ChatMessage>>,
    /// Backend selector: alias (`nemotron-120b`, `gemma-4`, `gpt-oss`) or model id.
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub conversation_id: Option<String>,
    #[serde(default)]
    pub temperature: Option<f32>,
    #[serde(default)]
    pub max_tokens: Option<u32>,
}

/// Response body for `POST /v1/chat`.
#[derive(Debug, Serialize)]
pub struct ChatResponse {
    pub id: String,
    pub response: String,
    pub model: String,
    pub conversation_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
}

/// Token usage statistics.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Usage {
    pub prompt_tokens: Option<u32>,
    pub completion_tokens: Option<u32>,
    pub total_tokens: Option<u32>,
}

// =============================================================================
// Health / models
// =============================================================================

/// Response body for `GET /health`.
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub timestamp: String,
    pub version: String,
    pub backends: Vec<crate::clients::registry::BackendHealth>,
}

/// Single model entry for `GET /v1/models`.
#[derive(Debug, Serialize)]
pub struct ModelInfo {
    pub name: String,
    pub alias: String,
    pub role: String,
    pub endpoint: String,
    pub status: String,
    pub timeout_secs: u64,
}

/// Response body for `GET /v1/models`.
#[derive(Debug, Serialize)]
pub struct ModelsResponse {
    pub default: String,
    pub models: Vec<ModelInfo>,
}

// =============================================================================
// OpenAI-compatible chat types (vLLM request/response)
// =============================================================================

/// A single message in the OpenAI chat format.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// Request body for vLLM `/v1/chat/completions` (OpenAI-compatible).
#[derive(Debug, Serialize)]
pub struct OpenAIChatCompletionRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

/// Response body from vLLM `/v1/chat/completions` (OpenAI-compatible).
#[derive(Debug, Deserialize)]
pub struct OpenAIChatCompletionResponse {
    pub id: Option<String>,
    pub choices: Vec<OpenAIChoice>,
    pub usage: Option<Usage>,
    pub model: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct OpenAIChoice {
    pub index: Option<u32>,
    pub message: OpenAIResponseMessage,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct OpenAIResponseMessage {
    pub role: Option<String>,
    pub content: Option<String>,
}

// =============================================================================
// OpenAI-compatible embeddings (POST /v1/embeddings)
// =============================================================================

/// `input` may be a single string or an array of strings.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum EmbeddingInput {
    Single(String),
    Batch(Vec<String>),
}

/// Request body for `POST /v1/embeddings` (OpenAI-compatible). The `model`
/// field is accepted but ignored — the fastembed model is fixed at startup.
#[derive(Debug, Deserialize)]
pub struct EmbeddingRequest {
    /// Accepted for OpenAI compatibility but ignored — the embedding model is
    /// fixed at startup.
    #[serde(default)]
    #[allow(dead_code)]
    pub model: Option<String>,
    pub input: EmbeddingInput,
}

#[derive(Debug, Serialize)]
pub struct EmbeddingObject {
    pub object: String,
    pub embedding: Vec<f32>,
    pub index: usize,
}

#[derive(Debug, Serialize)]
pub struct EmbeddingResponse {
    pub object: String,
    pub data: Vec<EmbeddingObject>,
    pub model: String,
    pub usage: EmbeddingUsage,
}

#[derive(Debug, Serialize)]
pub struct EmbeddingUsage {
    pub prompt_tokens: u32,
    pub total_tokens: u32,
}
