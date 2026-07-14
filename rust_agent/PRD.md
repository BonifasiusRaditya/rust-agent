# Product Requirements Document (PRD)
## AI-RAN Agentic System — Full Project (8-Week Milestone)

| Field | Value |
|---|---|
| Project | LLM-based Agentic System for AI-RAN (O-RAN Intent-Based Networking) |
| Owning Lab | BMW Lab, NTUST |
| Document Type | Full Project PRD (All 8 Milestones) |
| Period Covered | Monday, June 29, 2026 – Friday, August 21, 2026 |
| Author | Raditya (Research Assistant) |
| Intended Reader | AI coding/execution agent (Claude Code / Continue.dev agent) + human reviewer |
| Status | Active — Week 2 In Progress (Week 1 ✅ Done) |

---

## 1. Purpose of This Document

This PRD is the single source of truth for the full 8-week AI-RAN Agentic System project. It covers all milestones from initial model deployment (Week 1) through project finalization and handover (Week 8).

**How to use this document:**
- **Completed weeks** (Week 1): Summary of what was done, retained for historical context.
- **Current week** (Week 2): Fully specced with detailed requirements, technical approach, deliverables, and Definition of Done (DoD) for each day.
- **Future weeks** (Weeks 3–8): Structured stubs aligned with the 8-week milestone table. Each stub will be expanded into full spec as that week approaches.

An AI coding agent executing this PRD should:
1. Understand **why** each task exists (context, not just instructions).
2. Know **exactly what to build** for the current week, including interfaces, data shapes, and acceptance criteria.
3. Self-verify each day's output against explicit **Definition of Done (DoD)** checklists.
4. Escalate ambiguity or blockers using the **Open Questions / Risk** section rather than silently guessing.
5. Treat future-week stubs as planning references only — do not execute future weeks ahead of schedule.

---

## 2. Background & System Context

### 2.1 Research Context

The research program builds **agentic LLM systems for O-RAN (Open Radio Access Network)** architectures, targeting:
- **Intent-Based Networking (IBN)**: translating high-level operator intents into RAN configuration actions.
- **Closed-loop control** integration with Near-RT RIC and Non-RT RIC.
- **xApp** (Near-RT RIC applications, sub-second to 1s control loops) and **rApp** (Non-RT RIC applications, non-real-time optimization/policy loops) interfacing.
- **Autonomous optimization decisions**: the LLM reads telemetry logs via Long Term Memory (RAG), then determines actions such as traffic steering or server power saving.
- **Lab administration**: the LLM serves as a productivity assistant for file management, research document summarization, and finance tracking.

### 2.2 System Architecture

```
┌──────────────────────────────────────────────────────────────────┐
│                    AGENTIC AI-RAN SYSTEM                          │
│                                                                    │
│  ┌────────────────────────────────────────────────────────────┐   │
│  │                  OpenClaw (Orchestration Layer)             │   │
│  │  - Intent parsing & multi-step reasoning                   │   │
│  │  - Tool calling & agent loop management                    │   │
│  │  - RAG pipeline (vector DB, embeddings, memory)            │   │
│  │  - Lab assistant tools (file, admin, summarization)        │   │
│  └──────────────────────────┬─────────────────────────────────┘   │
│                             │ HTTP                                 │
│  ┌──────────────────────────▼─────────────────────────────────┐   │
│  │            Rust Agent Backend (Infrastructure Layer)        │   │
│  │  - Fast API gateway & multi-backend routing                 │   │
│  │  - Streaming support for near-RT control loops              │   │
│  │  - O-RAN interface bridge (xApp / rApp REST/gRPC)          │   │
│  │  - Health aggregation across all vLLM backends              │   │
│  └─────────┬─────────────────────┬────────────────────────────┘   │
│            │                     │                                 │
│     ┌──────▼──────┐       ┌──────▼──────┐                         │
│     │  vLLM .122  │       │  vLLM .126  │                         │
│     │ Nemotron    │       │  Gemma 4    │                         │
│     │ 120B        │       │             │                         │
│     └─────────────┘       └─────────────┘                         │
│                                                                    │
│  (Future: Near-RT RIC / xApp / rApp live integration)             │
└──────────────────────────────────────────────────────────────────┘
```

### 2.3 Core Models & Frameworks

| Component | Type | Role |
| :--- | :--- | :--- |
| **Nemotron 120B** | LLM (vLLM, server .122) | Central reasoning & SMO brain. Processes natural language intents, generates JSON configs for O-Cloud, autonomously determines optimization steps via RAG over telemetry logs. |
| **Gemma 4** | LLM (vLLM, server .126) | Lightweight auxiliary tasks: code autocomplete (Continue.dev), quick queries, and lab admin processing to save compute on primary DGX. |
| **Whisper** | ASR Model (server .128) | Voice input interface. Transcribes administrator voice commands into text for OpenClaw and the central brain. |
| **GPT-OSS** | LLM (DGX Spark) | Extended capabilities & evaluation backend. Secondary analysis, testing, and validation benchmarks against Nemotron. |
| **OpenClaw** | Agentic Framework | Orchestration layer. Manages agent loops, tool calling, RAG pipeline, long-term memory, and lab assistant tool integration. |
| **Rust agent-server** | Infrastructure Service | Low-latency API gateway. Routes requests to vLLM backends, handles streaming for near-RT loops, and bridges to O-RAN xApp/rApp interfaces. |

### 2.4 Why Rust for the Agent Backend

Rust is chosen for the agent backend (not the LLM serving layer, which remains vLLM/Python) for:
- Low-latency, memory-safe orchestration suitable for closed-loop control paths that may eventually sit near Near-RT RIC (sub-second loop budgets).
- Strong async ecosystem (Tokio, Axum) for concurrent API routing to multiple model backends (Nemotron, Gemma, Whisper) and to xApp/rApp interfaces.
- Clear FFI/story for future integration with O-RAN SC components, many of which expose gRPC/REST interfaces consumable from Rust.

---

## 3. Goals & Non-Goals

### 3.1 Project Goals (All 8 Weeks)

| Goal | Description | Target Week |
|---|---|---|
| **Model Deployment & Benchmarking** | Deploy Whisper, Gemma 4, and Nemotron 120B. Benchmark all models. | Week 1 ✅ |
| **Rust Infrastructure Layer** | Build low-latency Rust API gateway routing requests across vLLM backends. | Week 2 |
| **RAG Pipeline** | Vector DB + embedding + retrieval pipeline grounding agent decisions in Netlab telemetry. | Week 2 |
| **O-RAN Interface & IBN** | Rust O-RAN interface stubs; OpenClaw generates Traffic Steering and Energy Saving JSON configs via Nemotron. | Week 3 |
| **Multi-Model Integration** | Deploy GPT-OSS; implement intelligent model routing (complex → Nemotron, lightweight → GPT-OSS/Gemma 4). | Week 4 |
| **Lab Assistant Tools** | File management, admin/finance logging, and document summarization as OpenClaw tools via Rust API. | Week 5 |
| **System Automation & Edge Cases** | Monitoring dashboard, automated anomaly alerts, API auth, edge case handling, dual-workload testing. | Week 6 |
| **Performance Stress Testing** | Concurrent load testing, RAG accuracy under load, bottleneck optimization, 24-hour stability test. | Week 7 |
| **Finalization & Handover** | Code freeze, operational guide, evaluation metrics, development report, final presentation. | Week 8 |

### 3.2 Non-Goals (Explicitly Out of Scope for This Project)

- Production-grade multi-tenancy or horizontal scaling.
- Fine-tuning or quantization changes to any deployed model.
- UI/frontend work — this project is backend/data-layer only.
- Live deployment to a production O-RAN network (all O-RAN integration this project delivers is demo/simulation quality).

---

## 4. Environment & Constraints (Applies to All Weeks)

| Constraint | Detail |
|---|---|
| Hardware | DGX Spark, GB10 Blackwell, 128GB unified memory, ARM64 |
| CUDA | 13.0 |
| Privilege | **No sudo, no Docker, no `apt install`.** All installs must be user-space. |
| Python package management | `uv` (already established in Week 1) |
| Rust toolchain | Installed via `rustup` in user space (`$HOME/.cargo`) |
| Vector DB | Must run as user-space process or embedded library — no root-owned services |
| Model endpoints | Nemotron: `http://140.118.122.122:8000/v1` · Gemma 4: server .126 · Whisper: server .128 |
| Network | ARM64 binaries only — verify crate/binary availability for `aarch64` before selecting dependencies |

**Standing instruction:** Before writing code each week, verify tool/crate availability on ARM64 + no-root constraints. If a preferred crate/binary has no ARM64 build or requires root, substitute and document the substitution.

---

## 5. Milestone Breakdown

---

### ✅ Week 1 — June 29 – July 03, 2026: Initial Deployment and Benchmarking

**Status: COMPLETE**

| Day | Task | Deliverable | Status |
|---|---|---|---|
| Monday, June 29 | Initialize DGX Spark environment. Install and deploy Whisper model. | Whisper running with verified transcription. | ✅ Done |
| Tuesday, June 30 | Install and deploy Gemma 4. Verify text output. | Gemma 4 running and generating coherent output. | ✅ Done |
| Wednesday, July 01 | Structure GitHub repository. Write Whisper deployment documentation. Push to repo. | Whisper docs complete, repo organized. | ✅ Done |
| Thursday, July 02 | Write Gemma 4 deployment docs. Finalize setup instructions. Prepare testing datasets. | Gemma 4 docs complete with testing datasets. | ✅ Done |
| Friday, July 03 | Run Nemotron 120B benchmark on server .122. Run Gemma 4 throughput benchmark. Consolidate report. | Consolidated benchmark report (Nemotron + Gemma 4). | ✅ Done |

**Key findings from Week 1 carried into Week 2:**
- Nemotron's thinking-mode verbosity causes slow responses — generous timeouts required (300s in current `.env`).
- vLLM endpoint at `.122` confirmed: `http://140.118.122.122:8000/v1`, no API key required.
- Model name confirmed: `nvidia/NVIDIA-Nemotron-3-Super-120B-A12B-NVFP4`.
- `uv` established as Python package manager; no sudo available on DGX Spark.

---

### 🔄 Week 2 — July 06 – July 10, 2026: Rust Infrastructure Layer & RAG Pipeline

**Status: IN PROGRESS**

#### Week 2 System Position

```
┌─────────────────────────────────────────────────────────────────┐
│                     AGENTIC AI-RAN SYSTEM                        │
│                                                                   │
│  ┌───────────────┐        ┌─────────────────────────────────┐   │
│  │  Rust Agent   │◄──────►│   vLLM API (.122)                │   │
│  │  Backend      │  HTTP  │   Nemotron-3-Super-120B          │   │
│  │  (THIS WEEK)  │        │   (OpenAI-compatible endpoint)   │   │
│  └───────┬───────┘        └─────────────────────────────────┘   │
│          │                                                       │
│          │ embed / query                                         │
│          ▼                                                       │
│  ┌───────────────┐        ┌─────────────────────────────────┐   │
│  │  Vector DB    │◄──────►│  RAG Pipeline (Wed)             │   │
│  │  (THIS WEEK)  │        │  - Embedding fn                 │   │
│  │  Netlab logs  │        │  - Retrieval + context assembly │   │
│  └───────────────┘        └─────────────────────────────────┘   │
│          ▲                                                       │
│          │ ingest (Thu)                                          │
│  ┌───────────────────────────┐                                  │
│  │ Historical Netlab logs +   │                                  │
│  │ Network telemetry (dummy)  │                                  │
│  └───────────────────────────┘                                  │
└─────────────────────────────────────────────────────────────────┘
```

---

#### ✅ Day 1 — Monday, July 06, 2026: Rust Backend Initialization & vLLM Connectivity

**Status: DONE**

**Context:** Foundation service — the API gateway that everything else this week attaches to.

**Detailed Requirements**
- Initialize Rust project (Cargo workspace with `agent-server` crate).
- Implement API routing skeleton:
  - `GET /health` — liveness check.
  - `POST /v1/chat` — accepts `{ "prompt": string, "conversation_id": optional string }`, proxies to Nemotron vLLM, returns model response.
  - `GET /v1/models` — returns configured model metadata.
- Typed HTTP client (`reqwest`) wrapper around vLLM OpenAI-compatible API.
  - Config-driven base URL via `.env` (`dotenvy`), never hardcoded.
  - Timeout: 300s (configurable, set high for Nemotron thinking mode).
  - Structured error mapping (no panics on I/O/network paths).
- Structured logging via `tracing` crate.

**Deliverables**
- Compilable Rust codebase (`cargo build` succeeds with zero errors, warnings addressed or explicitly allowed with comment).
- Running server that responds to `/health`.
- Successful round-trip: `POST /v1/chat` → Nemotron vLLM `.122` → coherent text response returned to caller.
- A short `curl` or HTTPie test transcript saved as evidence.

**Definition of Done (DoD)**
- [x] `cargo build --release` succeeds on the DGX Spark (ARM64) with no root/sudo steps.
- [x] `/health` returns `200 OK`.
- [x] `/v1/chat` returns a real Nemotron-generated response for a test prompt (not a mock).
- [x] Timeout and error paths tested (e.g., point at a wrong port, confirm graceful error, not crash).
- [x] Config values (host, port, timeout) are externalized, not hardcoded.
- [x] Code committed to the project's version control with a clear commit message.

---

#### Day 2 — Tuesday, July 07, 2026: OpenClaw Environment Setup & End-to-End Agentic Call

**Context:** The Rust backend is now running. Today we bring OpenClaw online — the orchestration brain — and wire it through the Rust agent-server to reach Nemotron. A successful end-to-end agentic call through the full stack is the Day 2 gate.

**Detailed Requirements**
- **Install OpenClaw on the lab server (DGX Spark)**:
  - Install OpenClaw and all dependencies in user-space (no sudo, no Docker). Use `uv` for any Python dependencies required by OpenClaw if it has a Python layer.
  - Confirm OpenClaw's runtime requirements (Node.js version, Python version, etc.) and satisfy them within the DGX Spark user-space constraints.
  - Verify the installation with a basic smoke test (e.g., `openclaw --version` or equivalent health check).
- **Configure OpenClaw to use the Rust agent-server as its LLM gateway**:
  - Point OpenClaw's LLM provider/backend configuration to the Rust agent-server endpoint: `http://<DGX-SPARK-IP>:3000`.
  - OpenClaw should route all LLM calls through `POST /v1/chat` on the Rust backend — NOT directly to the vLLM endpoint on `.122`. The Rust layer is the single gateway.
  - Document the OpenClaw config file/section that controls the LLM backend URL.
- **Run a basic agentic call end-to-end**:
  - Send a natural language prompt to OpenClaw (e.g., "What is the current status of the O-RAN lab?").
  - Trace the full call path: OpenClaw → Rust `/v1/chat` → vLLM `.122` → Nemotron → response → back to OpenClaw → returned to user.
  - Confirm the response is a real Nemotron-generated answer, not a mock or cached response.
  - Log the round-trip latency end-to-end.

**Architecture after Day 2:**
```
User / CLI
    │
    ▼
OpenClaw (Orchestration)
    │  HTTP POST /v1/chat
    ▼
Rust Agent-Server (:3000)
    │  HTTP → vLLM OpenAI API
    ▼
Nemotron 120B (vLLM, .122:8000)
    │
    ▼
Response back to OpenClaw → User
```

**Deliverables**
- OpenClaw running on the DGX Spark, confirmed with a smoke-test screenshot or terminal output.
- OpenClaw config file showing the Rust agent-server as the LLM backend (committed to repo).
- End-to-end call log: input prompt → OpenClaw log → Rust request log → Nemotron response → final output returned to OpenClaw.

**Definition of Done**
- [ ] OpenClaw installed and running on DGX Spark without sudo/Docker.
- [ ] OpenClaw config correctly points to Rust agent-server (`http://<IP>:3000`), not directly to vLLM.
- [ ] A basic agentic call completes end-to-end and returns a real Nemotron-generated response.
- [ ] Rust backend logs confirm the forwarded request was received and proxied to Nemotron.
- [ ] Round-trip latency recorded and noted in `progress-log.md`.
- [ ] Config committed to version control.

**Risks / Watch-items**
- OpenClaw's install constraints (Node.js / Python version requirements) may conflict with existing DGX Spark environment — verify compatibility before starting install.
- Network routing between OpenClaw (DGX Spark) and Rust agent-server (same machine or different?) needs to be confirmed — use `localhost:3000` if co-located, or the DGX Spark's LAN IP if remote.
- If OpenClaw's LLM gateway config does not natively support a custom base URL, check if it supports OpenAI-compatible endpoints (the Rust backend follows OpenAI API conventions).

---

#### Day 3 — Wednesday, July 08, 2026: OpenClaw RAG Pipeline & Initial Netlab Log Ingestion

**Context:** OpenClaw is running and can reach Nemotron via the Rust gateway. Today we configure OpenClaw's built-in RAG pipeline, ingest initial Netlab log samples as the knowledge base, and verify that Nemotron's responses are grounded in retrieved context.

**Detailed Requirements**
- **Configure OpenClaw RAG pipeline**:
  - Enable OpenClaw's RAG/long-term memory feature and configure its vector store backend (OpenClaw manages its own vector DB internally or via a configured provider — identify which, and configure it to store Netlab log embeddings).
  - Configure the embedding model OpenClaw will use. Important: Nemotron-3-Super-120B is a generative model — **do not use it as an embedder** (Week 1 flagged this misconfiguration). Use a dedicated embedding model available in the stack, or one OpenClaw can invoke directly. Document the chosen embedding model and justify the choice.
  - Set the chunk size and retrieval top-K parameters appropriate for Netlab log entries.
- **Ingest initial Netlab log samples as knowledge base**:
  - Collect a representative initial batch of Netlab log entries (even a small curated set of 50–100 entries is sufficient to validate the pipeline today; full ingestion happens Thursday).
  - Ingest the samples into OpenClaw's knowledge base via its ingestion interface (CLI command, API call, or document upload — whichever OpenClaw exposes).
  - Confirm the samples are indexed and retrievable.
- **Connect Nemotron as the generation backend**:
  - Verify that when OpenClaw performs a RAG query, the generation step calls Nemotron via the Rust agent-server (not a different model or a direct vLLM call bypassing Rust).
  - Trace the RAG call path: query → OpenClaw embed → vector search → retrieve chunks → prompt assembly → Rust `/v1/chat` → Nemotron → grounded response.
- **Validate RAG is actually grounding responses**:
  - Run at least 3 test queries that reference content present in the ingested log samples.
  - Confirm that OpenClaw's responses reference or reflect the retrieved log content — not purely Nemotron's parametric knowledge.

**RAG Call Path after Day 3:**
```
User Query (via OpenClaw)
    │
    ▼
[OpenClaw: Embed Query] ──► [Vector Store: Similarity Search] ──► [Top-K Netlab Log Chunks]
    │                                                                        │
    └──────────────────────► [Prompt Assembly] ◄────────────────────────────┘
                                    │
                                    ▼ HTTP POST /v1/chat
                           Rust Agent-Server (:3000)
                                    │
                                    ▼
                           Nemotron 120B (vLLM .122)
                                    │
                                    ▼
                          Grounded Response → OpenClaw → User
```

**Deliverables**
- OpenClaw RAG pipeline configured and functional, with embedding model and vector store settings committed to repo.
- Initial Netlab log batch ingested into OpenClaw knowledge base (confirm with ingestion success log).
- 3 test query transcripts showing OpenClaw responses grounded in retrieved log content (attach to `progress-log.md`).

**Definition of Done**
- [ ] OpenClaw RAG pipeline enabled and configured (embedding model confirmed as NOT Nemotron-as-embedder).
- [ ] Initial Netlab log samples (≥ 50 entries) successfully ingested and indexed.
- [ ] RAG query path verified end-to-end: OpenClaw → vector search → Nemotron via Rust → grounded response.
- [ ] At least 3 test queries produce responses visibly informed by retrieved log content.
- [ ] Embedding model choice documented with justification (in `progress-log.md` or a `docs/rag-config.md` file).

**Risks / Watch-items**
- If no embedding model is available in the current stack, this is the week's single biggest blocking risk — flag it immediately on Day 3 morning; do not substitute Nemotron as the embedder.
- OpenClaw's internal RAG/vector store may have its own constraints (supported vector DB backends, max document size, embedding dimensions) — check OpenClaw's documentation before choosing parameters.
- Define a max-chunks-per-query policy to keep Nemotron response latency bounded given its known thinking-mode verbosity.

---

#### Day 4 — Thursday, July 09, 2026: Full Data Ingestion into OpenClaw Knowledge Base & Indexing Verification

**Context:** The RAG pipeline is functional with initial samples. Today we ingest the full historical Netlab activity logs and synthetic O-RAN telemetry data into OpenClaw's knowledge base, then verify that retrieval is correct and semantically meaningful at scale.

**Detailed Requirements**
- **Ingest full historical Netlab activity logs**:
  - Identify all available historical Netlab log sources (file paths, formats — syslog, JSON, CSV, etc.). Coordinate with lab members if access is needed.
  - Chunk log entries appropriately before ingestion (by session, time-window, or component — not one raw line per chunk if that fragments context).
  - Normalize timestamps and severity levels to match the schema established on Day 2/3.
  - Ingest all available entries into OpenClaw's knowledge base. Use OpenClaw's ingestion interface (batch upload or CLI); build a repeatable ingestion script so re-ingestion is possible after parameter changes.
- **Ingest network telemetry dummy data**:
  - Generate realistic synthetic O-RAN telemetry (KPIs: PRB utilization, RSRP, SINR, throughput, handover counts) consistent with typical O-RAN KPI ranges (3GPP/O-RAN Alliance norms).
  - Tag all synthetic entries clearly (`source: telemetry_dummy`) so they are never confused with real data downstream.
  - Ingest into OpenClaw knowledge base alongside real logs.
- **Verify indexing and retrieval quality**:
  - Run count checks: confirm total indexed records match expected input volume (real logs + synthetic telemetry).
  - Spot-check 5+ random records by ID to confirm content integrity after ingestion.
  - Run representative similarity search queries and verify returned results are semantically relevant (e.g., querying about "handover failure" should return entries related to handover events, not random unrelated logs).

**Deliverables**
- Repeatable ingestion script (Python or shell) committed to the repo under `scripts/` or `data/`.
- Populated OpenClaw knowledge base with all available historical Netlab logs + tagged dummy telemetry.
- Verification report: record counts per source (real vs. dummy), plus 5+ spot-check similarity query results demonstrating correct retrieval.

**Definition of Done**
- [ ] Ingestion script is repeatable/idempotent (re-running does not create duplicates — use upsert or deduplication by content hash or stable ID).
- [ ] Record counts documented: total real Netlab log entries ingested + total dummy telemetry entries ingested.
- [ ] Synthetic telemetry entries are clearly distinguishable from real logs via `source: telemetry_dummy` tag.
- [ ] At least 5 spot-check similarity queries return semantically sensible, contextually relevant results.
- [ ] Ingestion sources and synthetic data assumptions documented in `progress-log.md` (what was real vs. synthetic, and why).

**Risks / Watch-items**
- If real historical Netlab logs are limited in volume, document this honestly — Friday's recall testing should account for a small real-data corpus and not overclaim recall generalization.
- Synthetic telemetry KPI ranges must be realistic enough to produce meaningful retrieval results in later demos — sanity-check against O-RAN KPI norms before ingesting.
- OpenClaw's knowledge base may have rate limits or batch size constraints on ingestion — test with a small batch first before full-scale ingestion.

---

#### Day 5 — Friday, July 10, 2026: Context Recall Tests via OpenClaw, Prompt Optimization, Hybrid Architecture Documentation

**Context:** Closing the loop — run structured recall tests through OpenClaw, optimize the RAG retrieval prompt, and publish complete documentation of the hybrid OpenClaw + Rust architecture on GitHub.

**Detailed Requirements**
- **Context recall tests via OpenClaw**:
  - Construct a test set of at least 10–15 representative queries with known "correct" or "expected relevant" log/telemetry entries (ground truth built from Thursday's ingested data).
  - For each query, issue the query through OpenClaw's RAG interface and measure:
    - **Recall@K** (did the expected relevant record appear in top-K retrieved chunks?), for K = 3 and K = 5 at minimum.
    - Qualitative check: does Nemotron's final response accurately reflect the retrieved context, or does it hallucinate beyond it?
  - Log retrieved chunk IDs, similarity scores, and Nemotron's final answer for every test query.
- **Optimize retrieval prompt structure in OpenClaw**:
  - Based on recall test results, iterate on:
    - Number of retrieved chunks included in the prompt (top-K value).
    - Chunk ordering strategy (most relevant first vs. chronological order).
    - System prompt wording — add explicit instruction to Nemotron to say "insufficient context" when retrieved chunks don't cover the question (reduces hallucination).
    - Truncation/summarization strategy if individual chunks are too long.
  - Document before/after prompt template versions and the improvement observed.
- **Document hybrid architecture (OpenClaw + Rust) on GitHub**:
  - Push a `docs/hybrid-architecture.md` (or update `README.md`) covering:
    - Full system diagram: User → OpenClaw → Rust Agent-Server → vLLM (.122) → Nemotron.
    - Component roles: OpenClaw (orchestration, RAG, tool calling), Rust backend (gateway, routing, streaming), Nemotron (generation), vector store (retrieval memory).
    - How to set up and run the system (install steps, config env vars, OpenClaw config, Rust `.env`).
    - Known limitations (limited real Netlab data volume, dummy telemetry caveats, embedding model choice).
    - Context recall test results summary (Recall@3, Recall@5 numbers, example query/response pairs).

**Deliverables**
- A **Context Recall Test Report** (markdown file in `docs/` or `progress-log.md`) with methodology, results table, and qualitative analysis.
- Final optimized OpenClaw prompt template, with before/after comparison documented.
- Hybrid architecture documentation pushed and committed to GitHub.

**Definition of Done**
- [ ] Recall@3 and Recall@5 computed and reported numerically for ≥ 10 test queries (not just anecdotal impressions).
- [ ] At least one concrete before/after example demonstrating that prompt optimization improved answer quality or reduced hallucination.
- [ ] Hybrid architecture doc (OpenClaw + Rust) pushed to GitHub, readable without context from this PRD or chat history.
- [ ] Known limitations documented honestly.
- [ ] Week 2 milestone table can be checked off end-to-end with evidence links (commits, test transcripts, screenshots).

**Risks / Watch-items**
- Small ground-truth sets can make recall metrics noisy — note sample size limitations in the report rather than presenting numbers as statistically robust.
- Avoid over-optimizing the prompt to the specific test queries in a way that wouldn't generalize (a form of overfitting) — mention this risk in the report if the test set is small.

---

### Week 3 — July 13 – July 17, 2026: Rust O-RAN Interface & Intent-Based Networking

**Status: UPCOMING — Stub (will be fully specced by end of Week 2)**

**Context:** This week shifts from infrastructure to application logic — implementing the O-RAN interface in Rust and building the first Intent-Based Networking (IBN) decision workflows in OpenClaw backed by Nemotron.

| Day | Task | Expected Output | Deliverable |
|---|---|---|---|
| Monday, July 13 | Design Rust O-RAN interface spec: define endpoint stubs for xApp and rApp communication. Design JSON schema for O-RAN parameters and map IBN commands. | Finalized JSON schema document and Rust O-RAN interface stubs committed. | JSON schema + Rust stubs |
| Tuesday, July 14 | Implement Traffic Steering decision logic in OpenClaw. OpenClaw generates TS JSON config via Nemotron. Rust proxies config to O-Cloud interface stub. | Traffic Steering logic ready and tested end-to-end via OpenClaw → Rust. | TS logic + test evidence |
| Wednesday, July 15 | Implement Energy Saving decision logic in OpenClaw. Program conflict resolution between Traffic Steering and Energy Saving. Test ES parameter generation. | Energy Saving logic ready with conflict resolution verified. | ES logic + conflict resolution code |
| Thursday, July 16 | Build Rust HTTP client to send JSON configs to O-Cloud interface. Coordinate connection parameters with Pogi. Test payload delivery. | Agent-to-controller link verified: OpenClaw → Rust → O-Cloud. | Integration test log |
| Friday, July 17 | Execute simulated network optimization scenario. Monitor O-Cloud simulated feedback. Record Nemotron decision accuracy via OpenClaw. | Simulation result report documenting IBN decision accuracy. | Simulation report |

**Pre-conditions (must be true at start of Week 3):**
- Week 2 RAG pipeline functional end-to-end.
- Vector DB populated with Netlab logs.
- Architecture documentation for Week 2 pushed to GitHub.

---

### Week 4 — July 20 – July 24, 2026: GPT-OSS Deployment & Multi-Model Integration

**Status: UPCOMING — Stub**

**Context:** Add a second model (GPT-OSS) to the system and implement intelligent routing logic so the agent selects the right model for each task class — complex O-RAN decisions go to Nemotron, lightweight queries go to GPT-OSS or Gemma 4.

| Day | Task | Expected Output | Deliverable |
|---|---|---|---|
| Monday, July 20 | Select suitable GPT-OSS model. Allocate VRAM partition on DGX Spark. Download GPT-OSS weights. | Model downloaded and ready for deployment. | Downloaded weights |
| Tuesday, July 21 | Deploy GPT-OSS via vLLM. Configure Rust backend to route to GPT-OSS endpoint. Register GPT-OSS as a second model in OpenClaw. | GPT-OSS running with verified output; accessible via Rust and OpenClaw. | GPT-OSS endpoint + routing config |
| Wednesday, July 22 | Prepare benchmark dataset for GPT-OSS. Run latency and throughput tests. Compare metrics with Nemotron. | Performance comparison report between GPT-OSS and Nemotron. | Benchmark report |
| Thursday, July 23 | Implement model selection logic in OpenClaw: route complex O-RAN tasks to Nemotron, lightweight tasks to GPT-OSS or Gemma 4. Test routing behavior. | Intelligent model routing working reliably via OpenClaw + Rust. | Routing logic + test log |
| Friday, July 24 | Run network analytics scenario using GPT-OSS via OpenClaw. Log JSON output accuracy vs Nemotron baseline. Document GPT-OSS integration on GitHub. | Analytics accuracy log with complete integration documentation. | Analytics log + docs |

**Pre-conditions:**
- Week 3 IBN scenarios functional.
- Rust backend stable and tested under normal load.

---

### Week 5 — July 27 – July 31, 2026: Lab Assistant Tools Integration via OpenClaw

**Status: UPCOMING — Stub**

**Context:** Extend OpenClaw's capabilities beyond O-RAN control into general lab productivity: file management, administrative logging, and document summarization — all as callable tools within the agent loop.

| Day | Task | Expected Output | Deliverable |
|---|---|---|---|
| Monday, July 27 | Implement file search tool in OpenClaw. Map natural language instructions to file system operations. Test directory traversal via OpenClaw tool call. | File management tool working correctly as an OpenClaw tool. | File tool code + test |
| Tuesday, July 28 | Implement administrative tool in OpenClaw. Create finance logging schema. Connect logging tool to Rust backend for persistent storage. | Admin tool functional with logging schema in place. | Admin tool + schema |
| Wednesday, July 29 | Integrate document summarization as an OpenClaw tool. Build and expose tool API endpoints via Rust backend. Test tool API responses. | Summarization tool verified and returning correct responses via API. | Summarization tool + API endpoints |
| Thursday, July 30 | Run end-to-end lab assistant scenario via OpenClaw: file management + summarization + logging. Record execution latency per tool. Debug bottlenecks. | Successful end-to-end tool execution log with latency recorded. | E2E test log + latency record |
| Friday, July 31 | Optimize lab assistant tool accuracy and prompt templates. Refine error handling in Rust backend. Update GitHub documentation. | System accuracy report and updated tool documentation. | Accuracy report + docs |

**Pre-conditions:**
- Week 4 multi-model routing stable.
- GPT-OSS or Gemma 4 available for lightweight lab-assistant tasks (to avoid burning Nemotron VRAM on simple queries).

---

### Week 6 — August 03 – August 07, 2026: System Automation and Edge Case Handling

**Status: UPCOMING — Stub**

**Context:** Move from functional correctness to operational robustness — monitoring, alerting, security hardening, and edge case handling under real-world conditions.

| Day | Task | Expected Output | Deliverable |
|---|---|---|---|
| Monday, Aug 03 | Build monitoring dashboard for Rust backend and OpenClaw agent decisions. Connect dashboard to Rust health endpoint and OpenClaw logs. Verify data visualization. | Dashboard operational with accurate real-time visualization. | Dashboard code + screenshot |
| Tuesday, Aug 04 | Implement automated alert system for network anomalies. OpenClaw detects anomalies via RAG; Rust triggers alert routing. Test alert pipeline. | Alert system verified and functioning end-to-end. | Alert pipeline + test log |
| Wednesday, Aug 05 | Conduct security review of Rust API endpoints. Implement basic API key authentication in Rust. Test access controls. | Authentication working with access controls enforced on Rust gateway. | Auth implementation + test |
| Thursday, Aug 06 | Identify edge cases in IBN commands via OpenClaw. Program fallback responses and rule-based overrides. Test error messages and graceful degradation. | Edge case handling log documenting fallback behavior. | Edge case log |
| Friday, Aug 07 | Run dual workload test: OpenClaw executes lab assistant and O-RAN optimization simultaneously via Rust. Monitor VRAM usage and Rust backend stability. | Dual-task stability log confirming system stability under concurrent load. | Stability log |

**Pre-conditions:**
- Week 5 lab assistant tools functional.
- Full system pipeline (OpenClaw → Rust → vLLM) stable under single-workload conditions.

---

### Week 7 — August 10 – August 14, 2026: Performance Stress Testing and Refinement

**Status: UPCOMING — Stub**

**Context:** Push the system to its limits, surface failure modes before the final presentation, and optimize for reliability under sustained load.

| Day | Task | Expected Output | Deliverable |
|---|---|---|---|
| Monday, Aug 10 | Conduct stress testing on Rust backend. Send concurrent HTTP requests from OpenClaw and simulate peak O-RAN load. Log API failure rates. | Stress test report with failure rate and latency analysis. | Stress test report |
| Tuesday, Aug 11 | Evaluate OpenClaw RAG accuracy under heavy load. Analyze retrieval speed from knowledge base. Tune retrieval parameters and indexing. | RAG evaluation report with optimized retrieval configuration. | RAG evaluation report |
| Wednesday, Aug 12 | Investigate bottlenecks in OpenClaw → Rust → vLLM pipeline. Optimize API payload size and connection pooling in Rust. Apply fixes. | Bottleneck resolution report with measured latency improvements. | Bottleneck report |
| Thursday, Aug 13 | Run extended 24-hour stability test. Monitor memory usage in vLLM. Monitor Rust backend uptime. Monitor OpenClaw agent loop stability. | 24-hour uptime log confirming full system reliability. | 24-hour uptime log |
| Friday, Aug 14 | Refine system prompts for Nemotron and GPT-OSS via OpenClaw. Retest failed edge cases. Finalize prompt templates. | Updated and finalized system prompts for both models. | Final prompt templates |

**Pre-conditions:**
- Week 6 edge cases and security implemented.
- All subsystems (OpenClaw, Rust, vLLM, Vector DB) operationally stable.

---

### Week 8 — August 17 – August 21, 2026: Project Finalization and Handover

**Status: UPCOMING — Stub**

**Context:** Code freeze, documentation completeness, and delivery of all final artifacts to the lab supervisor.

| Day | Task | Expected Output | Deliverable |
|---|---|---|---|
| Monday, Aug 17 | Execute strict code freeze. Clean up repository branches. Merge all pull requests. | Code freeze confirmed with clean repository. | Clean repo + merge log |
| Tuesday, Aug 18 | Draft operational guide for Netlab members. Cover OpenClaw configuration, Rust gateway setup, and O-Cloud integration steps. Review for clarity. | Operational guide document ready for review. | Operational guide |
| Wednesday, Aug 19 | Finalize O-RAN success evaluation metrics. Calculate network efficiency gains and IBN decision accuracy. Format data for presentation. | Metrics definition document with efficiency gains calculated. | Metrics document |
| Thursday, Aug 20 | Draft the complete system development report. Include all benchmark charts, architecture diagrams, and RAG evaluation results. Review against objectives. | Complete development report finalized. | Development report |
| Friday, Aug 21 | Prepare final presentation slides. Conduct mock presentation. Submit final deliverables to lab supervisor. | Project submitted with all deliverables complete. | Presentation + submission |

---

## 6. Cross-Cutting Technical Requirements

| Area | Requirement |
|---|---|
| Version control | Daily commits minimum; meaningful messages; architecture doc lives in-repo |
| Configuration | No hardcoded hosts/ports/paths anywhere; `.env`/`config.toml` pattern from Day 1 used consistently across all weeks |
| Logging | `tracing`-based structured logs across all Rust modules; retrieval scores logged for every RAG query (needed for Friday) |
| Error handling | No `unwrap()`/`panic!()` on I/O or network paths in shipped code; use `Result` + proper error types |
| Testing | At minimum: integration tests hitting `/health`, `/v1/chat`, and `/v1/rag/query`; unit tests for schema (de)serialization |
| Reproducibility | Ingestion and setup steps must be scriptable/repeatable, not manual one-off actions |
| Security (baseline) | No secrets committed to git; `.env.example` provided instead of real `.env`; API key auth added Week 6 |
| ARM64 compliance | All binaries/crates verified for `aarch64` before adoption; substitutions documented |

---

## 7. Success Metrics

### Week 2 (Current)

| Metric | Target |
|---|---|
| Rust backend build success | 100% (clean `cargo build --release`) |
| vLLM `.122` round-trip success rate (manual test batch) | ≥ 95% of test prompts return valid responses within timeout |
| Vector DB uptime during dev/testing | Stable across the week without data loss |
| Ingested record count | All available historical Netlab logs + ≥ 5,000 synthetic telemetry records |
| Recall@3 on test query set | Target ≥ 70% (baseline for Week 2; expected to improve in later milestones) |
| Documentation completeness | Architecture doc covers all components in §5 Day 5 requirements |

### Project-Level (Weeks 3–8)

| Metric | Target | Target Week |
|---|---|---|
| IBN JSON config accuracy (TS + ES scenarios) | ≥ 85% correct JSON output vs. ground-truth schema | Week 3 |
| Model routing precision | GPT-OSS/Gemma 4 selected for ≥ 90% of lightweight queries | Week 4 |
| Lab assistant tool success rate | ≥ 95% of file/admin/summarization tool calls complete without error | Week 5 |
| Anomaly alert pipeline latency | Alert triggered within 5s of anomaly detection | Week 6 |
| Rust backend stress test failure rate | ≤ 1% under peak concurrent load | Week 7 |
| 24-hour stability | Zero unplanned restarts; memory usage stable (no leak) | Week 7 |
| Final deliverables completeness | All 5 Week 8 artifacts submitted on time to lab supervisor | Week 8 |

---

## 8. Open Questions / Items Requiring Human Confirmation

1. ~~Exact host/port and authentication requirement for the vLLM endpoint at `.122`~~ — **Resolved**: `http://140.118.122.122:8000/v1`, no API key required, model `nvidia/NVIDIA-Nemotron-3-Super-120B-A12B-NVFP4`.
2. **Location/format of real historical Netlab logs** (file path, syslog server, or export format) — needed before Day 4 (Thursday July 09) can proceed with real data.
3. **Availability of a dedicated embedding model** in the current stack — must be resolved before Day 3 (Wednesday July 08). If none exists, this is a blocking risk for RAG pipeline.
4. Whether the vector DB must be reachable by services beyond the Rust backend this week (affects embedded vs. server-mode choice).
5. Definition of "network telemetry dummy data" ranges — confirm whether specific O-RAN KPIs are expected (aligned with 3GPP/O-RAN Alliance definitions) or general-purpose synthetic data is sufficient.
6. **Week 3 (pre-condition)**: Confirm O-Cloud interface connection parameters and API spec with Pogi before July 16.

---

## 9. Risk Register

| Risk | Likelihood | Impact | Mitigation | Relevant Week |
|---|---|---|---|---|
| Nemotron latency (verbose thinking mode) degrades RAG responsiveness | Medium | Medium | Bound timeouts (300s), consider prompt instructions to reduce verbosity, measure and report actual latencies | 2 |
| No embedding model available, blocking real RAG pipeline | Medium | High | Surface immediately on Day 3 morning; do not substitute Nemotron as embedder | 2 |
| Vector DB Rust client immaturity | Medium | Low–Medium | Abstract via `VectorStoreClient` trait; fall back to REST/gRPC calls if needed | 2 |
| Limited real Netlab log volume | Medium | Medium | Document honestly in Friday's report; don't overstate generalizability | 2 |
| ARM64 crate/binary incompatibility | Low–Medium | Medium | Verify ARM64 support before adopting any new crate/binary; document substitutions | All |
| O-Cloud interface spec unclear for Week 3 | Medium | High | Coordinate with Pogi by end of Week 2 | 3 |
| VRAM contention when running GPT-OSS + Nemotron simultaneously | Medium | Medium | Profile VRAM usage before Week 4; plan partition strategy | 4 |
| Scope creep into Near-RT RIC/xApp live integration | Low | Medium | Explicitly out of scope per §3.2 — defer beyond 8-week project | All |

---

## 10. Review & Sign-off Process

At the end of each day, append a short **Daily Report** to `progress-log.md` in the repo containing:
1. What was completed vs. planned (checklist against that day's DoD).
2. Any deviations from this PRD's defaults, with rationale.
3. Blockers or open questions raised (cross-reference §8 if applicable).
4. Evidence links (commit hashes, test transcripts, screenshots).

At the end of each week, review this PRD's Success Metrics and the weekly milestone table against the accumulated daily reports to determine whether the week is complete, partially complete, or needs carry-over. Update the week's status header accordingly.

**Before starting each new week**, fully expand that week's stub section in this PRD into Detailed Requirements → Technical Approach → DoD for each day. Repeat this pattern week by week.

---

## Appendix A: Full 8-Week Milestone Table

| Week | Day | Task | Expected Output | Status |
|---|---|---|---|---|
| **Week 1** | Monday, June 29 | Initialize DGX Spark environment. Deploy Whisper model. | Whisper running with verified transcription capability. | ✅ Done |
| | Tuesday, June 30 | Deploy Gemma 4 model. Verify text output functionality. | Gemma 4 running and generating coherent text output. | ✅ Done |
| | Wednesday, July 01 | Structure GitHub repository. Write Whisper deployment documentation. Push code to repository. | Whisper documentation complete and repository well-organized. | ✅ Done |
| | Thursday, July 02 | Write Gemma 4 deployment documentation. Finalize setup instructions. Prepare testing datasets. | Gemma 4 documentation complete with ready-to-use testing datasets. | ✅ Done |
| | Friday, July 03 | Run Nemotron 120B benchmark on server .122. Run Gemma 4 throughput benchmark. Consolidate benchmark report. | Consolidated benchmark report covering Nemotron and Gemma 4. | ✅ Done |
| **Week 2** | Monday, July 06 | Initialize Rust backend for AI Agent. Configure Axum API routing. Connect Rust backend to vLLM API on server .122. | Compilable Rust codebase with functioning API routing and verified vLLM proxy. | ✅ Done |
| | Tuesday, July 07 | Set up vector database. Define schema for Netlab logs. Establish Rust backend connection. | Vector DB operational and connected to Rust backend. | - |
| | Wednesday, July 08 | Configure OpenClaw RAG pipeline. Ingest initial Netlab log samples as knowledge base. Connect Nemotron as generation backend. | RAG pipeline functional end-to-end: query → retrieve → generate via Nemotron. | - |
| | Thursday, July 09 | Ingest full historical Netlab activity logs and network telemetry dummy data. Verify indexing and retrieval quality. | Data correctly indexed; retrieval returns relevant Netlab log context for test queries. | - |
| | Friday, July 10 | Execute context recall tests via OpenClaw. Optimize retrieval prompt structure. Document hybrid architecture on GitHub. | Context recall test report and hybrid architecture documentation pushed to GitHub. | - |
| **Week 3** | Monday, July 13 | Design Rust O-RAN interface spec: define endpoint stubs for xApp and rApp communication. Design JSON schema for O-RAN parameters and map IBN commands. | Finalized JSON schema document and Rust O-RAN interface stubs committed. | - |
| | Tuesday, July 14 | Implement Traffic Steering decision logic in OpenClaw. OpenClaw generates TS JSON config via Nemotron. Rust proxies config to O-Cloud interface stub. | Traffic Steering logic ready and tested end-to-end via OpenClaw → Rust. | - |
| | Wednesday, July 15 | Implement Energy Saving decision logic in OpenClaw. Program conflict resolution between Traffic Steering and Energy Saving. Test ES parameter generation. | Energy Saving logic ready with conflict resolution verified. | - |
| | Thursday, July 16 | Build Rust HTTP client to send JSON configs to O-Cloud interface. Coordinate connection parameters with Pogi. Test payload delivery. | Agent-to-controller link verified: OpenClaw → Rust → O-Cloud. | - |
| | Friday, July 17 | Execute simulated network optimization scenario. Monitor O-Cloud simulated feedback. Record Nemotron decision accuracy via OpenClaw. | Simulation result report documenting IBN decision accuracy. | - |
| **Week 4** | Monday, July 20 | Select suitable GPT-OSS model. Allocate VRAM partition on DGX Spark. Download GPT-OSS weights. | Model downloaded and ready for deployment. | - |
| | Tuesday, July 21 | Deploy GPT-OSS via vLLM. Configure Rust backend to route to GPT-OSS endpoint. Register GPT-OSS as a second model in OpenClaw. | GPT-OSS running with verified output; accessible via Rust and OpenClaw. | - |
| | Wednesday, July 22 | Prepare benchmark dataset for GPT-OSS. Run latency and throughput tests. Compare metrics with Nemotron. | Performance comparison report between GPT-OSS and Nemotron. | - |
| | Thursday, July 23 | Implement model selection logic in OpenClaw: route complex O-RAN tasks to Nemotron, lightweight tasks to GPT-OSS or Gemma 4. Test routing behavior. | Intelligent model routing working reliably via OpenClaw + Rust. | - |
| | Friday, July 24 | Run network analytics scenario using GPT-OSS via OpenClaw. Log JSON output accuracy vs Nemotron baseline. Document GPT-OSS integration on GitHub. | Analytics accuracy log with complete integration documentation. | - |
| **Week 5** | Monday, July 27 | Implement file search tool in OpenClaw. Map natural language instructions to file system operations. Test directory traversal via OpenClaw tool call. | File management tool working correctly as an OpenClaw tool. | - |
| | Tuesday, July 28 | Implement administrative tool in OpenClaw. Create finance logging schema. Connect logging tool to Rust backend for persistent storage. | Admin tool functional with logging schema in place. | - |
| | Wednesday, July 29 | Integrate document summarization as an OpenClaw tool. Build and expose tool API endpoints via Rust backend. Test tool API responses. | Summarization tool verified and returning correct responses via API. | - |
| | Thursday, July 30 | Run end-to-end lab assistant scenario via OpenClaw: file management + summarization + logging. Record execution latency per tool. Debug bottlenecks. | Successful end-to-end tool execution log with latency recorded. | - |
| | Friday, July 31 | Optimize lab assistant tool accuracy and prompt templates. Refine error handling in Rust backend. Update GitHub documentation. | System accuracy report and updated tool documentation. | - |
| **Week 6** | Monday, Aug 03 | Build monitoring dashboard for Rust backend and OpenClaw agent decisions. Connect dashboard to Rust health endpoint and OpenClaw logs. Verify data visualization. | Dashboard operational with accurate real-time visualization. | - |
| | Tuesday, Aug 04 | Implement automated alert system for network anomalies. OpenClaw detects anomalies via RAG; Rust triggers alert routing. Test alert pipeline. | Alert system verified and functioning end-to-end. | - |
| | Wednesday, Aug 05 | Conduct security review of Rust API endpoints. Implement basic API key authentication in Rust. Test access controls. | Authentication working with access controls enforced on Rust gateway. | - |
| | Thursday, Aug 06 | Identify edge cases in IBN commands via OpenClaw. Program fallback responses and rule-based overrides. Test error messages and graceful degradation. | Edge case handling log documenting fallback behavior. | - |
| | Friday, Aug 07 | Run dual workload test: OpenClaw executes lab assistant and O-RAN optimization simultaneously via Rust. Monitor VRAM usage and Rust backend stability. | Dual-task stability log confirming system stability under concurrent load. | - |
| **Week 7** | Monday, Aug 10 | Conduct stress testing on Rust backend. Send concurrent HTTP requests from OpenClaw and simulate peak O-RAN load. Log API failure rates. | Stress test report with failure rate and latency analysis. | - |
| | Tuesday, Aug 11 | Evaluate OpenClaw RAG accuracy under heavy load. Analyze retrieval speed from knowledge base. Tune retrieval parameters and indexing. | RAG evaluation report with optimized retrieval configuration. | - |
| | Wednesday, Aug 12 | Investigate bottlenecks in OpenClaw → Rust → vLLM pipeline. Optimize API payload size and connection pooling in Rust. Apply fixes. | Bottleneck resolution report with measured latency improvements. | - |
| | Thursday, Aug 13 | Run extended 24-hour stability test. Monitor memory usage in vLLM. Monitor Rust backend uptime. Monitor OpenClaw agent loop stability. | 24-hour uptime log confirming full system reliability. | - |
| | Friday, Aug 14 | Refine system prompts for Nemotron and GPT-OSS via OpenClaw. Retest failed edge cases. Finalize prompt templates. | Updated and finalized system prompts for both models. | - |
| **Week 8** | Monday, Aug 17 | Execute strict code freeze. Clean up repository branches. Merge all pull requests. | Code freeze confirmed with clean repository. | - |
| | Tuesday, Aug 18 | Draft operational guide for Netlab members. Cover OpenClaw configuration, Rust gateway setup, and O-Cloud integration steps. Review for clarity. | Operational guide document ready for review. | - |
| | Wednesday, Aug 19 | Finalize O-RAN success evaluation metrics. Calculate network efficiency gains and IBN decision accuracy. Format data for presentation. | Metrics definition document with efficiency gains calculated. | - |
| | Thursday, Aug 20 | Draft the complete system development report. Include all benchmark charts, architecture diagrams, and RAG evaluation results. Review against objectives. | Complete development report finalized. | - |
| | Friday, Aug 21 | Prepare final presentation slides. Conduct mock presentation. Submit final deliverables to lab supervisor. | Project submitted with all deliverables complete. | - |

---

*End of PRD. This document covers the full 8-week project (June 29 – August 21, 2026). The current week's section is fully specced; future week stubs will be expanded as each week approaches. Append daily progress reports to `progress-log.md` — do not modify this PRD's historical record sections.*