use axum::extract::State;
use axum::Json;
use tracing::{info, warn};
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{ChatMessage, ChatRequest, ChatResponse, Usage};
use crate::state::AppState;

/// `POST /v1/chat` — friendly, buffered chat wrapper for quick testing and
/// simple clients. Accepts `{ "prompt": "..." }` or `{ "messages": [...] }`,
/// with an optional `model` selector (alias or model id). For full
/// OpenAI-compatibility and streaming, clients use `/v1/chat/completions`.
pub async fn chat(
    State(state): State<AppState>,
    Json(payload): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, AppError> {
    let messages = build_messages(&payload)?;

    let conversation_id = payload
        .conversation_id
        .clone()
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let client = state.registry.resolve(payload.model.as_deref());
    info!(
        conversation_id = %conversation_id,
        backend = %client.alias(),
        turns = messages.len(),
        "received chat request"
    );

    let completion = client
        .chat_completion(messages, payload.temperature.or(Some(0.7)), payload.max_tokens)
        .await?;

    let response_text = completion
        .choices
        .first()
        .and_then(|c| c.message.content.clone())
        .unwrap_or_default();

    if response_text.is_empty() {
        warn!(conversation_id = %conversation_id, "vLLM returned an empty response");
    }

    Ok(Json(ChatResponse {
        id: completion.id.unwrap_or_else(|| Uuid::new_v4().to_string()),
        response: response_text,
        model: completion
            .model
            .unwrap_or_else(|| client.model_name().to_string()),
        conversation_id,
        usage: completion.usage.map(|u| Usage {
            prompt_tokens: u.prompt_tokens,
            completion_tokens: u.completion_tokens,
            total_tokens: u.total_tokens,
        }),
    }))
}

fn build_messages(payload: &ChatRequest) -> Result<Vec<ChatMessage>, AppError> {
    if let Some(messages) = &payload.messages {
        if messages.is_empty() {
            return Err(AppError::BadRequest("messages cannot be empty".into()));
        }
        return Ok(messages.clone());
    }
    match payload.prompt.as_deref().map(str::trim) {
        Some(p) if !p.is_empty() => Ok(vec![ChatMessage {
            role: "user".to_string(),
            content: p.to_string(),
        }]),
        _ => Err(AppError::BadRequest(
            "either 'prompt' or 'messages' must be provided".into(),
        )),
    }
}
