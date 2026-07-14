use std::env;
use std::path::PathBuf;

/// Application configuration, loaded entirely from environment variables
/// (via a `.env` file loaded by `dotenvy`, or real env vars). Nothing here
/// is hardcoded at call sites — every value has an env override.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub server_host: String,
    pub server_port: u16,

    /// Registered vLLM backends, keyed by a friendly alias (`nemotron-120b`, ...).
    pub backends: Vec<BackendConfig>,
    /// Alias of the backend used when a request does not name one.
    pub default_backend: String,

    /// API keys accepted on protected routes. Empty = authentication disabled.
    pub api_keys: Vec<String>,

    /// Base URL of the O-Cloud interface stub. `None` = use the built-in mock.
    pub ocloud_base_url: Option<String>,
    pub ocloud_timeout_secs: u64,

    /// Where finance-log entries are appended (JSON Lines).
    pub finance_log_path: PathBuf,
}

/// One vLLM backend the gateway can route to.
#[derive(Debug, Clone)]
pub struct BackendConfig {
    /// Friendly routing alias exposed to clients (e.g. `nemotron-120b`).
    pub alias: String,
    /// OpenAI-compatible base URL, e.g. `http://140.118.122.122:8000/v1`.
    pub base_url: String,
    /// Optional bearer key for the upstream vLLM server.
    pub api_key: Option<String>,
    /// Model id sent to vLLM in the request body.
    pub model_name: String,
    /// Request timeout (Nemotron's thinking mode can be slow).
    pub timeout_secs: u64,
    /// Human-facing role tag (`reasoning`, `lightweight`, `evaluation`).
    pub role: String,
}

/// (alias, env prefix, default model id, role) for the backends the gateway
/// knows how to auto-register. A backend is registered only if its
/// `<PREFIX>_BASE_URL` is set (nemotron additionally falls back to `VLLM_*`).
const KNOWN_BACKENDS: &[(&str, &str, &str, &str)] = &[
    (
        "nemotron-120b",
        "NEMOTRON",
        "nvidia/NVIDIA-Nemotron-3-Super-120B-A12B-NVFP4",
        "reasoning",
    ),
    ("gemma-4", "GEMMA", "google/gemma-4", "lightweight"),
    ("gpt-oss", "GPTOSS", "openai/gpt-oss-20b", "evaluation"),
];

impl AppConfig {
    /// Load configuration from the environment. Panics at startup (never at
    /// request time) on a malformed numeric value — fail fast, fail loud.
    pub fn from_env() -> Self {
        let global_timeout = parse_u64("VLLM_TIMEOUT_SECS", 120);

        let backends = load_backends(global_timeout);

        let default_backend = env::var("DEFAULT_BACKEND")
            .ok()
            .filter(|s| backends.iter().any(|b| &b.alias == s))
            .unwrap_or_else(|| backends[0].alias.clone());

        let api_keys = env::var("AGENT_API_KEYS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let ocloud_base_url = env::var("OCLOUD_BASE_URL")
            .ok()
            .map(|s| s.trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty());

        let finance_log_path = env::var("FINANCE_LOG_PATH")
            .unwrap_or_else(|_| "data/finance-log.jsonl".to_string())
            .into();

        Self {
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            server_port: parse_u16("SERVER_PORT", 3000),
            backends,
            default_backend,
            api_keys,
            ocloud_base_url,
            ocloud_timeout_secs: parse_u64("OCLOUD_TIMEOUT_SECS", 15),
            finance_log_path,
        }
    }
}

/// Build the backend registry from env. Always yields at least the Nemotron
/// backend so the gateway can boot even with a bare `.env`.
fn load_backends(global_timeout: u64) -> Vec<BackendConfig> {
    let mut backends = Vec::new();

    for (alias, prefix, default_model, role) in KNOWN_BACKENDS {
        // Nemotron additionally honours the legacy `VLLM_*` variables.
        let base_url = env::var(format!("{prefix}_BASE_URL")).ok().or_else(|| {
            if *alias == "nemotron-120b" {
                env::var("VLLM_BASE_URL").ok()
            } else {
                None
            }
        });

        let Some(base_url) = base_url.map(|s| s.trim_end_matches('/').to_string()) else {
            continue;
        };

        let model_name = env::var(format!("{prefix}_MODEL_NAME"))
            .ok()
            .or_else(|| {
                if *alias == "nemotron-120b" {
                    env::var("VLLM_MODEL_NAME").ok()
                } else {
                    None
                }
            })
            .unwrap_or_else(|| default_model.to_string());

        let api_key = env::var(format!("{prefix}_API_KEY"))
            .ok()
            .or_else(|| {
                if *alias == "nemotron-120b" {
                    env::var("VLLM_API_KEY").ok()
                } else {
                    None
                }
            })
            .filter(|s| !s.is_empty());

        let timeout_secs = parse_u64(&format!("{prefix}_TIMEOUT_SECS"), global_timeout);

        backends.push(BackendConfig {
            alias: alias.to_string(),
            base_url,
            api_key,
            model_name,
            timeout_secs,
            role: role.to_string(),
        });
    }

    // Guarantee a usable default even when no backend env vars are present.
    if backends.is_empty() {
        backends.push(BackendConfig {
            alias: "nemotron-120b".to_string(),
            base_url: "http://140.118.122.122:8000/v1".to_string(),
            api_key: None,
            model_name: KNOWN_BACKENDS[0].2.to_string(),
            timeout_secs: global_timeout,
            role: "reasoning".to_string(),
        });
    }

    backends
}

fn parse_u16(key: &str, default: u16) -> u16 {
    env::var(key)
        .ok()
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap_or_else(|_| panic!("{key} must be a valid u16")))
        .unwrap_or(default)
}

fn parse_u64(key: &str, default: u64) -> u64 {
    env::var(key)
        .ok()
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap_or_else(|_| panic!("{key} must be a valid u64")))
        .unwrap_or(default)
}
