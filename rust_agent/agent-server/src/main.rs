mod auth;
mod clients;
mod config;
mod error;
mod finance;
mod metrics;
mod models;
mod oran;
mod routes;
mod state;

use std::sync::Arc;

use axum::routing::{get, post};
use axum::{middleware, Router};
use fastembed::{EmbeddingModel, TextEmbedding, TextInitOptions};
use tokio::net::TcpListener;
use tokio::sync::Mutex;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing::info;

use clients::ocloud_client::OCloudClient;
use clients::registry::BackendRegistry;
use config::AppConfig;
use finance::FinanceStore;
use metrics::Metrics;
use oran::store::OranStore;
use state::SharedState;

#[tokio::main]
async fn main() {
    // Load .env (silently ignore if missing — env vars may be set directly).
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,agent_server=debug,tower_http=info".into()),
        )
        .with_target(true)
        .init();

    let config = AppConfig::from_env();
    info!(
        host = %config.server_host,
        port = config.server_port,
        backends = config.backends.len(),
        default = %config.default_backend,
        auth = !config.api_keys.is_empty(),
        ocloud = ?config.ocloud_base_url,
        "configuration loaded"
    );
    for b in &config.backends {
        info!(alias = %b.alias, model = %b.model_name, endpoint = %b.base_url, role = %b.role, "backend registered");
    }

    // Local embedding model (all-MiniLM-L6-v2, 384-dim). Downloaded on first
    // run to the fastembed cache; subsequent starts reuse the cached weights.
    info!("initializing local embedding model (all-MiniLM-L6-v2)...");
    let embedder = TextEmbedding::try_new(
        TextInitOptions::new(EmbeddingModel::AllMiniLML6V2).with_show_download_progress(true),
    )
    .expect("failed to initialize fastembed — check ARM64 ONNX Runtime availability");
    info!("embedding model ready (all-MiniLM-L6-v2, 384-dim)");

    let registry = BackendRegistry::from_config(&config).expect("failed to build backend registry");
    let ocloud = OCloudClient::new(&config).expect("failed to build O-Cloud client");

    let state = Arc::new(SharedState {
        registry,
        embedder: Mutex::new(embedder),
        ocloud,
        oran: OranStore::new(),
        finance: FinanceStore::new(config.finance_log_path.clone()),
        metrics: Metrics::new(),
        api_keys: config.api_keys.clone(),
        default_backend: config.default_backend.clone(),
    });

    let app = Router::new()
        // Health & introspection
        .route("/health", get(routes::health::health_check))
        .route("/metrics", get(routes::metrics::get_metrics))
        .route("/v1/models", get(routes::models::list_models))
        // LLM gateway
        .route("/v1/chat", post(routes::chat::chat))
        .route("/v1/chat/completions", post(routes::completions::chat_completions))
        .route("/v1/embeddings", post(routes::embeddings::create_embedding))
        // O-RAN / IBN control path
        .route("/oran/traffic-steering", post(routes::oran::traffic_steering))
        .route("/oran/energy-saving", post(routes::oran::energy_saving))
        .route("/oran/feedback", get(routes::oran::feedback))
        .route("/v1/ibn/config", post(routes::ibn::receive_intent))
        // xApp / rApp interface stubs (Week 3 — PRD FR-08)
        .route("/oran/xapp/control", post(routes::oran::xapp_control))
        .route("/oran/rapp/policy", post(routes::oran::rapp_policy))
        // Lab-assistant persistence
        .route(
            "/tools/finance-log",
            post(routes::finance::create_entry).get(routes::finance::list_entries),
        )
        // Middleware (outermost first): trace → metrics → auth.
        .layer(middleware::from_fn_with_state(state.clone(), auth::require_api_key))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            routes::metrics::track_metrics,
        ))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = format!("{}:{}", config.server_host, config.server_port);
    let listener = TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("failed to bind to {addr}: {e}"));

    info!(addr = %addr, "agent-server starting");
    println!("🚀 agent-server listening on http://{addr}");
    println!("   GET  /health                 — aggregate + per-backend health");
    println!("   GET  /metrics                — latency/failure counters");
    println!("   GET  /v1/models              — registered vLLM backends");
    println!("   POST /v1/chat                — friendly buffered chat");
    println!("   POST /v1/chat/completions    — OpenAI-compatible proxy (SSE)");
    println!("   POST /v1/embeddings          — local embeddings (all-MiniLM-L6-v2)");
    println!("   POST /oran/traffic-steering  — validated TS config → O-Cloud");
    println!("   POST /oran/energy-saving     — validated ES config → O-Cloud");
    println!("   GET  /oran/feedback          — simulated O-Cloud feedback / accuracy");
    println!("   POST /oran/xapp/control      — xApp control stub (E2 interface)");
    println!("   POST /oran/rapp/policy       — rApp policy stub (A1 interface)");
    println!("   POST /v1/ibn/config          — generic IBN dispatch (legacy)");
    println!("   POST /tools/finance-log      — persist finance entry");

    axum::serve(listener, app)
        .await
        .expect("server encountered a fatal error");
}
