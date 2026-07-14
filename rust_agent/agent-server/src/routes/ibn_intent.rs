use axum::http::StatusCode;
use axum::response::Response;
use axum::body::Body;
use axum::http::header;
use serde_json::json;
use tracing::{error, info, warn};

use crate::clients::vllm_client::VllmClient;
use crate::error::AppError;
use crate::models::ChatMessage;
use crate::routes::oran::apply_traffic_steering;
use crate::state::AppState;

const TS_SYSTEM_PROMPT: &str = r#"
You are a Traffic Steering JSON configuration generator for an O-RAN Intent-Based Networking system.
Extract the user's intent into a STRICT JSON object conforming to the TrafficSteeringConfig schema.
Do NOT output any markdown, explanations, or text outside the JSON. ONLY output valid JSON.

Schema details:
- intent_id: A unique string identifier. Generate a random UUID-like string if not provided.
- action: MUST be exactly "traffic_steering"
- scope.cell_ids: Array of string cell IDs (e.g. ["cell_3", "cell_101"]).
- scope.slice_id: Optional string.
- scope.ue_group: Optional string.
- policy.objective: MUST be one of: "load_balance", "qos_priority", "offload", "latency_min".
- policy.target_cell: Optional string (the cell to steer traffic to).
- policy.traffic_ratio: Optional float between 0.0 and 1.0.
- policy.priority_class: Optional string.
- policy.duration_seconds: Optional integer >= 1.
- issued_by: MUST be exactly "nemotron-120b"
- timestamp: The current ISO8601 timestamp.
"#;

pub async fn handle_ts_intent(
    state: AppState,
    client: &VllmClient,
    user_prompt: String,
    stream: bool,
) -> Result<Response, AppError> {
    info!(backend = %client.alias(), "intercepting TS intent");

    // 1. Build prompt for Nemotron
    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: TS_SYSTEM_PROMPT.trim().to_string(),
        },
        ChatMessage {
            role: "user".to_string(),
            content: user_prompt.clone(),
        },
    ];

    // 2. Call Nemotron for JSON extraction (temperature 0 for determinism)
    let completion = client
        .chat_completion(messages, Some(0.0), Some(1024))
        .await?;

    let response_text = completion
        .choices
        .first()
        .and_then(|c| c.message.content.clone())
        .unwrap_or_default();

    // 3. Extract JSON
    let json_str = extract_json(&response_text).ok_or_else(|| {
        warn!("LLM failed to output JSON: {}", response_text);
        AppError::Internal("Nemotron failed to generate a valid JSON config.".into())
    })?;

    let json_val: serde_json::Value = serde_json::from_str(&json_str).map_err(|e| {
        error!(error = %e, json = %json_str, "LLM output invalid JSON");
        AppError::Internal(format!("Nemotron output invalid JSON: {}", e))
    })?;

    // 4. Apply Traffic Steering
    let ts_result = apply_traffic_steering(&state, json_val).await?;

    // 5. Format response to OpenClaw
    let reply_msg = format!(
        "✅ **Traffic Steering Intent Accepted**\n\
        - **Intent ID**: {}\n\
        - **Status**: {}\n\
        - **O-Cloud Delivery**: {}\n\
        \n\
        The O-Cloud interface stub has received your configuration.",
        ts_result.intent_id,
        ts_result.status,
        ts_result.delivery.outcome
    );

    build_openai_response(reply_msg, client.model_name(), stream)
}

fn extract_json(text: &str) -> Option<String> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    if start < end {
        Some(text[start..=end].to_string())
    } else {
        None
    }
}

fn build_openai_response(
    content: String,
    model_name: &str,
    stream: bool,
) -> Result<Response, AppError> {
    if stream {
        // Build a mock SSE stream
        let chunk1 = json!({
            "id": uuid::Uuid::new_v4().to_string(),
            "object": "chat.completion.chunk",
            "model": model_name,
            "choices": [{
                "index": 0,
                "delta": { "content": content },
                "finish_reason": null
            }]
        });
        
        let chunk2 = json!({
            "id": uuid::Uuid::new_v4().to_string(),
            "object": "chat.completion.chunk",
            "model": model_name,
            "choices": [{
                "index": 0,
                "delta": {},
                "finish_reason": "stop"
            }]
        });

        let sse_data = format!(
            "data: {}\n\ndata: {}\n\ndata: [DONE]\n\n",
            serde_json::to_string(&chunk1).unwrap(),
            serde_json::to_string(&chunk2).unwrap()
        );

        Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/event-stream")
            .header(header::CACHE_CONTROL, "no-cache")
            .body(Body::from(sse_data))
            .map_err(|e| AppError::Internal(format!("failed to build mock SSE: {e}")))
    } else {
        let resp = json!({
            "id": uuid::Uuid::new_v4().to_string(),
            "object": "chat.completion",
            "model": model_name,
            "choices": [{
                "index": 0,
                "message": {
                    "role": "assistant",
                    "content": content
                },
                "finish_reason": "stop"
            }]
        });

        Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_string(&resp).unwrap()))
            .map_err(|e| AppError::Internal(format!("failed to build response: {e}")))
    }
}
