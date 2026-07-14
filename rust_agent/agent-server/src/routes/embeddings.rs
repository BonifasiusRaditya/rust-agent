use axum::extract::State;
use axum::Json;
use tracing::{info, warn};

use crate::error::AppError;
use crate::models::{
    EmbeddingInput, EmbeddingObject, EmbeddingRequest, EmbeddingResponse, EmbeddingUsage,
};
use crate::state::AppState;

/// `POST /v1/embeddings`
///
/// OpenAI-compatible embedding endpoint powered by fastembed (all-MiniLM-L6-v2).
/// OpenClaw sends requests here when it needs to embed documents or queries
/// for its RAG pipeline (vector store indexing and similarity search).
///
/// Request format (OpenAI-compatible):
/// ```json
/// { "model": "text-embedding-3-small", "input": "text to embed" }
/// { "model": "text-embedding-3-small", "input": ["batch", "of", "texts"] }
/// ```
///
/// Response format (OpenAI-compatible):
/// ```json
/// { "object": "list", "data": [{ "object": "embedding", "embedding": [...], "index": 0 }], ... }
/// ```
pub async fn create_embedding(
    State(state): State<AppState>,
    Json(payload): Json<EmbeddingRequest>,
) -> Result<Json<EmbeddingResponse>, AppError> {
    // Normalise input: always work with a Vec<String>
    let texts: Vec<String> = match payload.input {
        EmbeddingInput::Single(s) => {
            if s.trim().is_empty() {
                return Err(AppError::BadRequest(
                    "embedding input cannot be empty".to_string(),
                ));
            }
            vec![s]
        }
        EmbeddingInput::Batch(batch) => {
            if batch.is_empty() {
                return Err(AppError::BadRequest(
                    "embedding input batch cannot be empty".to_string(),
                ));
            }
            batch
        }
    };

    let count = texts.len();
    info!(count, "Received embedding request");

    // Run fastembed (CPU inference — blocking, so we offload to a blocking thread
    // to avoid blocking the async executor).
    let state_clone = state.clone();
    let embeddings: Vec<Vec<f32>> = tokio::task::spawn_blocking(move || {
        let mut emb = state_clone.embedder.blocking_lock();
        emb.embed(texts, None)
    })
    .await
    .map_err(|e| {
        AppError::Internal(format!("embedding task panicked: {e}"))
    })?
    .map_err(|e| {
        AppError::Internal(format!("fastembed error: {e}"))
    })?;

    if embeddings.is_empty() {
        warn!("fastembed returned zero embeddings for non-empty input");
    }

    let data: Vec<EmbeddingObject> = embeddings
        .into_iter()
        .enumerate()
        .map(|(index, embedding)| EmbeddingObject {
            object: "embedding".to_string(),
            embedding,
            index,
        })
        .collect();

    info!(returned = data.len(), "Embeddings generated");

    Ok(Json(EmbeddingResponse {
        object: "list".to_string(),
        data,
        // Report the actual model name so OpenClaw's logs are accurate
        model: "all-MiniLM-L6-v2".to_string(),
        // fastembed doesn't expose token counts; return zeros (OpenAI-compatible)
        usage: EmbeddingUsage {
            prompt_tokens: 0,
            total_tokens: 0,
        },
    }))
}
