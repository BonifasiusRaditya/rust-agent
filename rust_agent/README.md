# Rust Agent-Server — LLM for AI-RAN

Deterministic, low-latency **execution and routing gateway** for the BMW Lab
*LLM for AI-RAN* project (NTUST). It is the infrastructure layer of the
three-layer architecture defined in [`PRD.md`](PRD.md):

```
OpenClaw (reasoning / RAG / tools)  →  Rust agent-server (this repo)  →  O-RAN interfaces
        probabilistic generation         deterministic execution            O-Cloud stub
```

The gateway is the **single API surface** every client (OpenClaw, dashboards,
Continue.dev) uses to reach any model, and the **only** component that touches
the O-RAN / O-Cloud interfaces. It isolates safety-critical execution from
probabilistic LLM output: nothing crosses to the O-Cloud interface unless it
passes schema validation and TS↔ES conflict resolution (PRD NFR-07).

Built with **Axum 0.8** (Tokio). Runs as a single static binary — no Docker, no
root — matching the bare-metal DGX Spark constraint.

---

## Features (PRD §5.2 coverage)

| Capability | Endpoint(s) | PRD |
| :--- | :--- | :--- |
| Aggregate + per-backend health | `GET /health` | FR-03, NFR-03 |
| Multi-backend model registry | `GET /v1/models` | FR-03, FR-13 |
| Friendly buffered chat | `POST /v1/chat` | FR-04 |
| OpenAI-compatible proxy + **SSE streaming** | `POST /v1/chat/completions` | §5.2, NFR-01 |
| Local embeddings (fastembed, all-MiniLM-L6-v2) | `POST /v1/embeddings` | FR-05/06 |
| Traffic-Steering config → O-Cloud | `POST /oran/traffic-steering` | FR-08/09 |
| Energy-Saving config + **TS↔ES conflict resolution** | `POST /oran/energy-saving` | FR-10 |
| Simulated O-Cloud feedback + decision accuracy | `GET /oran/feedback` | FR-12 |
| Generic IBN dispatch (legacy) | `POST /v1/ibn/config` | Week 2 scaffold |
| Finance-log persistence | `POST/GET /tools/finance-log` | FR-18 |
| Latency / failure counters | `GET /metrics` | FR-22, NFR-09 |
| **API-key authentication** (all routes except `/health`) | middleware | FR-24, NFR-05 |
| Health-aware multi-backend routing | registry | FR-15 |
| Connection pooling, deterministic error mapping | client layer | NFR-04 |

---

## Quick start

```bash
# 1. Configure
cp .env.example .env          # then edit .env (see Configuration below)

# 2. Build (no root required)
cargo build --release

# 3. Run
cargo run --release
# → 🚀 agent-server listening on http://0.0.0.0:3000
```

First start downloads the ~90 MB `all-MiniLM-L6-v2` embedding model to the
fastembed cache; later starts reuse it.

Smoke test:

```bash
curl -s localhost:3000/health | jq
curl -s localhost:3000/v1/models | jq
```

---

## Configuration

Everything is env-driven (via `.env` loaded by `dotenvy`, or real env vars).
See [`.env.example`](.env.example) for the annotated template. Highlights:

### Backends (multi-model registry)

Each backend auto-registers **only if its `*_BASE_URL` is set**. Client-facing
aliases are fixed: `nemotron-120b`, `gemma-4`, `gpt-oss`.

| Backend | Vars | Role |
| :--- | :--- | :--- |
| Nemotron 120B (.122) | `NEMOTRON_BASE_URL`, `NEMOTRON_MODEL_NAME`, `NEMOTRON_API_KEY`, `NEMOTRON_TIMEOUT_SECS` | reasoning |
| Gemma 4 (.126) | `GEMMA_*` | lightweight |
| GPT-OSS (Week 4) | `GPTOSS_*` | evaluation |

- Legacy `VLLM_BASE_URL` / `VLLM_MODEL_NAME` / `VLLM_API_KEY` still map to Nemotron.
- `DEFAULT_BACKEND` (default `nemotron-120b`) is used when a request names no model.
- Requests select a backend with the `"model"` field (alias **or** upstream model id);
  an unknown value falls back to the default backend (health-aware routing, FR-15).

### O-Cloud delivery

- `OCLOUD_BASE_URL` — target for validated O-RAN configs. **Leave empty to use the
  built-in mock** (accepts + logs configs, generates simulated feedback). This is
  the PRD R4 fallback so the Week-3 simulation runs even without Pogi's endpoint.
- `OCLOUD_TIMEOUT_SECS` — delivery timeout (default 15).

### Security & persistence

- `AGENT_API_KEYS` — comma-separated accepted keys. **Empty = auth disabled (dev).**
  When set, every route except `GET /health` requires
  `Authorization: Bearer <key>` or `X-API-Key: <key>`. Keys are never logged.
  Store `.env` with `chmod 0600` on the servers.
- `FINANCE_LOG_PATH` — JSONL file for finance entries (default `data/finance-log.jsonl`).
- `SERVER_HOST` / `SERVER_PORT` — bind address (default `0.0.0.0:3000`).
- `RUST_LOG` — tracing filter (default `info,agent_server=debug,tower_http=info`).

---

## API reference

### `GET /health`
Probes every backend concurrently. `status` is `ok` if any backend is healthy,
else `degraded`. Always HTTP 200 (reliable liveness signal).

```json
{ "status": "ok", "version": "0.2.0", "timestamp": "...",
  "backends": [ { "alias": "nemotron-120b", "status": "healthy", "role": "reasoning", ... } ] }
```

### `GET /v1/models`
Lists registered backends and the default alias.

### `POST /v1/chat`  (friendly wrapper)
```json
{ "prompt": "What is O-RAN?", "model": "nemotron-120b", "max_tokens": 256 }
```
Accepts `prompt` **or** `messages: [{role,content}]`. Returns
`{ id, response, model, conversation_id, usage }`.

### `POST /v1/chat/completions`  (OpenAI-compatible — OpenClaw's gateway)
Transparent proxy. Send a standard OpenAI chat body; `model` may be an alias.
`"stream": true` returns an SSE passthrough of the upstream token stream.

```bash
curl -N -X POST localhost:3000/v1/chat/completions -H 'content-type: application/json' \
  -d '{"model":"nemotron-120b","messages":[{"role":"user","content":"hi"}],"stream":true}'
```

### `POST /v1/embeddings`  (OpenAI-compatible)
Local fastembed inference (all-MiniLM-L6-v2, 384-dim). `input` is a string or
array of strings. Used by OpenClaw's RAG pipeline.

### `POST /oran/traffic-steering`
Body = a **TrafficSteeringConfig** (PRD §8.1). Validated → delivered to O-Cloud
→ registered as active for conflict resolution.

### `POST /oran/energy-saving`
Body = an **EnergySavingConfig** (PRD §8.2). Validated → **conflict-checked**
against active TS configs → delivered. An ES config targeting a cell under an
active TS config is rejected with **HTTP 409 `IBN_CONFLICT`** unless it carries
`policy.min_service_guarantee` or is issued as `operator_override` (Week-6
rule-based override). TS wins over ES by default.

### `GET /oran/feedback?limit=20`
Rolling simulated O-Cloud feedback and IBN **decision accuracy** (share of
applied configs whose synthetic KPI delta moved in the intended direction).

### `POST /v1/ibn/config`  (legacy)
`{ intent_id, action, parameters }` — merges the fields into a §8 config and
dispatches to the typed TS/ES pipeline. Prefer the `/oran/*` routes.

### `POST /tools/finance-log` · `GET /tools/finance-log`
Persist / read finance entries (PRD §8.4). Server fills `entry_id`, `date`,
`source` when omitted.

### `GET /metrics`
`requests_total`, `failures_total`, `failure_rate`, `avg_latency_ms`, and a
per-route breakdown. Consumed by the Week-6 dashboard.

### Error model
Every error is a structured JSON body — no panics on I/O paths:
```json
{ "error": { "code": "SCHEMA_VALIDATION_ERROR", "message": "...", "detail": { ... } } }
```
`VLLM_TIMEOUT` (504), `VLLM_CONNECTION_ERROR`/`VLLM_API_ERROR_*` (502),
`SCHEMA_VALIDATION_ERROR` (422), `IBN_CONFLICT` (409), `OCLOUD_ERROR` (502),
`UNAUTHORIZED` (401), `BAD_REQUEST` (400), `INTERNAL_ERROR` (500).

---

## Worked example — IBN control path

```bash
# 1. Traffic-steer cells 3 & 7
curl -X POST localhost:3000/oran/traffic-steering -H 'content-type: application/json' -d '{
  "intent_id":"11111111-1111-1111-1111-111111111111","action":"traffic_steering",
  "scope":{"cell_ids":["cell-3","cell-7"]},
  "policy":{"objective":"load_balance","traffic_ratio":0.4,"duration_seconds":600},
  "issued_by":"nemotron-120b","confidence":0.92}'
# → { "status":"accepted", "validation":"passed", "delivery":{ "outcome":"mock_accepted" } }

# 2. Energy-save cell-3 with NO guarantee → 409 conflict
curl -X POST localhost:3000/oran/energy-saving -H 'content-type: application/json' -d '{
  "intent_id":"22222222-2222-2222-2222-222222222222","action":"energy_saving",
  "scope":{"targets":[{"target_type":"cell","target_id":"cell-3"}]},
  "policy":{"mode":"sleep"},"issued_by":"nemotron-120b"}'
# → 409 IBN_CONFLICT (conflicting_intent_id: 1111...)

# 3. Same, WITH min_service_guarantee → accepted
#    add "min_service_guarantee":"keep 20% PRB" to policy → 200 accepted

# 4. Review decision accuracy
curl localhost:3000/oran/feedback | jq
```

---

## Project layout

```
rust_agent/                      (Cargo workspace)
├── .cargo/config.toml           target-dir redirect (Windows-only workaround)
├── .env.example                 annotated config template
├── PRD.md                       product spec (source of truth)
├── README.md                    this file
└── agent-server/                binary crate
    └── src/
        ├── main.rs              wiring: router, middleware, startup
        ├── config.rs            AppConfig + multi-backend env parsing
        ├── error.rs             AppError → structured JSON responses
        ├── models.rs            request/response + OpenAI-compatible types
        ├── state.rs             SharedState (registry, embedder, stores, metrics)
        ├── auth.rs              API-key middleware
        ├── metrics.rs           atomic latency/failure counters
        ├── finance.rs           JSONL finance-log persistence
        ├── clients/
        │   ├── registry.rs      health-aware multi-backend registry
        │   ├── vllm_client.rs   per-backend HTTP client (buffered + SSE proxy)
        │   └── ocloud_client.rs O-Cloud delivery client (+ mock fallback)
        ├── oran/
        │   ├── schema.rs        typed TS/ES configs (§8) + validation
        │   └── store.rs         active-TS store, conflict resolution, feedback
        └── routes/
            ├── health.rs  models.rs  chat.rs  completions.rs  embeddings.rs
            ├── oran.rs    ibn.rs     finance.rs  metrics.rs
```

---

## Design notes

- **Schema validation is typed, not string-based.** TS/ES configs deserialize
  into Rust structs (`oran/schema.rs`); serde enforces required fields and enum
  domains, `validate()` adds numeric-range / `minItems` checks. Invalid input is
  rejected with `422` before any O-Cloud call — the safety boundary of NFR-07.
- **Conflict resolution is deterministic and in-memory.** Active TS configs
  (with optional duration-based expiry) are tracked; an ES config intersecting
  an actively-steered cell is blocked unless it guarantees minimum service.
- **Streaming is a true passthrough.** `/v1/chat/completions` forwards the
  upstream SSE byte stream unbuffered, so time-to-first-token is bounded by vLLM,
  not the gateway (NFR-01).
- **No unwrap on request paths.** Connection refused, timeout, and non-2xx from
  vLLM all map to explicit `AppError` variants; the process never panics serving
  a request.
- **User-space only.** Static binary, file-backed persistence under a
  configurable path, `.env` with `0600` — nothing requires Docker or root.

---

## Deployment on the DGX Spark (bare-metal, no root)

```bash
# On the lab server (assumed co-located with OpenClaw on .126):
git clone <repo> && cd rust_agent
cp .env.example .env && $EDITOR .env       # set NEMOTRON_BASE_URL, AGENT_API_KEYS, ...
chmod 0600 .env
cargo build --release                       # rustup toolchain, user-space
nohup ./target/release/agent-server &        # or run under tmux / user systemd
```

Point OpenClaw's LLM endpoint at `http://<host>:3000/v1` (it will call
`/v1/chat/completions` and `/v1/embeddings`). Configure OpenClaw with the API
key if `AGENT_API_KEYS` is set.

> Note: `.cargo/config.toml` redirects the build target dir out of OneDrive for
> local Windows development. It is harmless on Linux/aarch64 but can be deleted
> on the DGX Spark.
```
