---
stepsCompleted: [1, 2, 3, 4, 5, 6, 7, 8]
inputDocuments:
  - _bmad-output/planning-artifacts/prd.md
  - _bmad-output/planning-artifacts/prd-validation-report.md
  - _bmad-output/planning-artifacts/ux-design-specification.md
  - business_spec.md
  - technical_spec.md
  - business_spec_validation_report.md
workflowType: 'architecture'
project_name: 'Julia-Merit'
user_name: 'Viktoriamedvedeva'
date: '2026-03-30'
lastStep: 8
status: 'complete'
completedAt: '2026-04-01'
---

# Architecture Decision Document

_This document builds collaboratively through step-by-step discovery. Sections are appended as we work through each architectural decision together._

## Project Context Analysis

### Requirements Overview

**Functional Requirements:**
52 FRs across 8 capability areas. The architecture must support a linear pipeline (upload → extract → review → submit) where each stage has distinct failure modes and recovery paths. Key architectural drivers:
- FR6-13: AI extraction is a black-box external call returning structured JSON. Must handle total failure (empty form for manual entry) and partial extraction (missing fields) as distinct states. The extraction prompt is an externalized content artifact (NFR27) — loaded at startup, updatable without rebuild. Prompt changes affect extraction quality with no rollback mechanism — this is a deployment risk to manage operationally.
- FR14-16: Split-screen PDF verification requires the PDF to remain in browser memory as a blob URL — never persisted server-side.
- FR17-31: Invoice form must adapt dynamically between sales and purchase schemas, recalculate totals, and support dynamic line item rows — all in vanilla JS. The frontend constructs JSON payloads matching Merit's exact schema, creating implicit coupling between frontend, Merit types (backend), and the AI extraction prompt — changes propagate to three locations, not two.
- FR32-37: Submission is a signed API call with no confirmation dialog. The review form IS the confirmation.
- FR38-42: Error handling must translate 5+ distinct Merit error patterns into human-readable messages while preserving all form data. Critically, Merit's 200-with-stacktrace response is indistinguishable from success at the HTTP level — the Merit client must always parse the response body and never trust the status code alone. Any response not matching known patterns must be caught and translated to a generic human-readable error with the raw status code logged for diagnostics.
- FR43-48: Tax rate resolution at startup with health validation. Multiple rates sharing the same percentage must be presented for manual selection.
- FR49-52: Liveness and readiness endpoints. Structured logs attributing failures to the correct subsystem.

**Non-Functional Requirements:**
28 NFRs across 6 categories. The architecture-defining NFRs are:
- **Modularity (NFR19, NFR20, NFR26):** AI extraction, Merit API client, web handlers, and configuration as separate modules with no cross-coupling. Both the AI extraction module and the Merit API client need trait boundaries — for provider-swapping (AI) and for testability (both). Without trait boundaries on both external integrations, integration testing requires real API credentials.
- **Statelessness (NFR10-12):** No global mutable state. Tax cache is read-only after init. Backend supports concurrent requests without refactoring.
- **Deployment (NFR24-25):** Single binary, `cargo build` on stable Rust, config via env vars.
- **Performance (NFR1-4):** 15s extraction, 5s submission, 2s page load — all achievable with async I/O and no heavy processing.
- **Security (NFR5-9):** Credentials never in logs/browser, HTTPS only, CORS restricted, private network prerequisite.

**Scale & Complexity:**

- Primary domain: Full-stack web application (Rust backend + vanilla HTML/JS frontend)
- Complexity level: Low-medium
- Estimated architectural components: 6 (startup orchestration, AI extraction, Merit API client, Merit types, HTTP handlers, frontend)

### Key Architectural Decision: AI Extraction Return Type

The context analysis surfaces a critical decision that must be resolved during architecture: **what does the AI extraction module return?**

| Option | Description | Trade-off |
|---|---|---|
| Merit-shaped JSON | Extraction returns JSON matching Merit's exact field names and structure | AI module is coupled to Merit's schema. Simpler pipeline — no mapping layer. But swapping AI provider means the new provider must also return Merit-shaped JSON. |
| Domain model | Extraction returns an intermediate invoice model defined by the application | AI module is decoupled from Merit. Requires a mapping layer (domain → Merit). But the extraction prompt still names specific fields, so the coupling shifts to the prompt. |

This decision shapes whether the "provider-agnostic" trait boundary (NFR19) is truly agnostic or just swappable-with-the-same-contract. It will be resolved in the architecture decisions phase.

### Technical Constraints & Dependencies

| Constraint | Source | Architectural Impact |
|---|---|---|
| No frontend framework | PRD, UX Spec | State management via DOM manipulation, no virtual DOM, no component lifecycle |
| Tailwind via CDN | UX Spec | No build step, no CSS purging in v1 |
| Single binary deployment | NFR24 | Backend embeds/serves static assets |
| Provider-agnostic AI extraction | NFR19 | Extraction module behind a trait — swappable without touching other code. Trait accepts raw PDF bytes as input; each provider implementation handles its own encoding and API format internally |
| AI model configurable | NFR19, What-If | AI model identifier must be configurable via environment variable, not hardcoded. Allows model upgrades without rebuild |
| Trait boundary on Merit client | NFR20, testability | Merit client behind a trait for integration testing without real API credentials |
| Merit API version pinned at compile time | Technical Spec | Merit data model (types) is compiled into the binary. A breaking API schema change requires code update and redeployment. The env-var base URL handles endpoint migration but not schema migration. Acceptable for v1 |
| Merit HMAC-SHA256 signing | Technical Spec | Internal to Merit client — handles timestamp generation, key encoding (ASCII, not base64-decoded), signature URL-encoding |
| Merit 200+stacktrace pattern | Technical Spec | Merit client must always parse response body — HTTP status code alone is unreliable |
| Merit unknown response patterns | Chaos Monkey | Any unrecognized Merit response (503, 502, network reset) must be caught, logged with raw status, and translated to a generic user-facing error |
| Merit date format `yyyyMMddHHmmss` | Technical Spec | Date conversion layer internal to Merit client |
| Tax cache at startup | FR43-46 | Hard startup dependency — if Merit API is unreachable, the app cannot serve requests. Readiness endpoint (FR52) gates traffic until cache is populated |
| Tax rate active/inactive filtering | What-If | The `gettaxes` endpoint may return historical/inactive rates. Verify during Phase 0 whether all returned rates are valid for new invoices |
| Extraction prompt at startup | NFR27 | Second startup dependency — prompt loaded from file, not compiled into binary. Prompt is a managed artifact: changes affect extraction quality with no automatic rollback |
| Tax cache staleness | Architectural trade-off | Cache is never refreshed after startup. A tax rate added to Merit mid-day won't be available until restart. Conscious v1 trade-off — v2 may add refresh mechanism |
| Request body size limit (10MB) | FR4 | Framework-level configuration on Axum multipart extractor, not application logic |
| PDF content validation | FR3, Security | Must validate PDF magic bytes (header `%PDF-`), not just file extension or browser MIME type. A renamed non-PDF wastes AI API cost and produces unpredictable results |
| No database | PRD | All state is ephemeral — in-memory only. Note: the first post-MVP feature (recent submissions list) will introduce persistence, breaking this assumption |
| PDF in memory only | NFR6 | No temp files, no disk writes for PDFs |
| Frontend-backend-prompt schema coupling | Merit types | Merit field names appear in three locations: backend types, frontend form builder, and AI extraction prompt. A Merit schema change requires updates to all three |
| CORS configuration | NFR8 | Must be configured at startup to match deployment origin. Misconfigured CORS silently breaks the frontend |
| GDPR / data processing | What-If, operational | The AI extraction module sends full PDF content to a third-party API. Invoices may contain personal data (names, addresses, VAT numbers of sole proprietors). Ensure appropriate Data Processing Agreement (DPA) is in place with the AI provider before production use. Not an architectural concern — a legal/operational prerequisite |

### Cross-Cutting Concerns Identified

| Concern | Affected Components | Strategy Needed |
|---|---|---|
| Error handling & translation | AI extraction, Merit client, HTTP handlers, frontend | Consistent error type hierarchy that maps external failures to user-facing messages. Merit's 200+stacktrace must be detected and translated. Unknown/unexpected responses must be caught with a generic fallback — never panic or pass raw errors to the user |
| Credential management | Startup orchestration, AI extraction, Merit client | Centralized config loaded from env vars, never logged or serialized |
| Logging & diagnostics | All backend components | Structured logging with subsystem attribution (AI, Merit, App). Unknown Merit responses logged with full status code and body for debugging |
| Graceful degradation | AI extraction → empty form, Merit errors → form preservation | Every external failure has a defined fallback that keeps the user unblocked |
| Request timeout handling | AI extraction (15s), Merit submission (5s) | Per-service timeout configuration with clear error messages on timeout |
| Timeout-retry-duplicate risk | Merit client, frontend | A network timeout during Merit submission may result in a submitted invoice with no confirmation. Retry may create a duplicate. Merit's duplicate BillNo/InvoiceNo rejection partially mitigates this — but only if the invoice number is the same. This is an inherent domain risk with no architectural fix in v1. Document for user awareness |
| Concurrency safety | Tax cache, prompt, request handling | Read-only shared state (Arc), async handlers, no mutexes needed |
| Testability | AI extraction, Merit client | Both external integrations need trait boundaries as test seams — mock implementations for unit/integration tests without real API credentials |
| AI output schema validation | AI extraction, HTTP handlers | AI extraction output must be validated against the expected schema. Unknown fields ignored (not cause errors). Missing required fields trigger partial-extraction path (FR13). Malformed JSON triggers full-failure path (empty form). This prevents non-deterministic AI output from crashing the pipeline |
| Frontend-backend-prompt schema coupling | Merit types, frontend form logic, extraction prompt | Merit's field names and data formats appear in three locations. Changes propagate to all three. Acceptable at this scale — document, don't abstract |
| Startup sequencing | Startup orchestration | All-or-nothing with content validation: env vars → tax cache fetch (with timeout, must return ≥1 rate) → prompt file load (must be non-empty) → CORS config → readiness. If any dependency fails, the app must not start. Clear failure logging for each stage |
| Prompt management | AI extraction, startup orchestration | Prompt is a managed deployment artifact. Changes affect extraction quality. No automatic rollback — operational discipline required |

### Frontend State Machine

The frontend is a state machine with 6 distinct states (richer than the 4 visual states described in the UX spec):

| State | Visible UI | Entry Condition |
|---|---|---|
| upload | Drop zone | App load, or after success auto-clear |
| extracting | Spinner | Valid PDF uploaded |
| review (pre-filled) | Split-screen: PDF + populated form | AI extraction succeeded |
| review (manual) | Split-screen: PDF + empty form | AI extraction failed — manual entry fallback |
| submitting | Form disabled, button spinner | Submit clicked |
| success | Merit ID displayed | Merit API returned success |

Error is not a separate state — it's a banner overlay on the review state with form data preserved.

**Double-submit prevention:** The transition to "submitting" state disables the submit button, preventing duplicate requests from the frontend. The backend does not implement idempotency — duplicate submissions will create duplicate invoices in Merit. This is a conscious v1 trade-off.

## Starter Template Evaluation

### Primary Technology Domain

Rust backend (Axum) + vanilla HTML/JS frontend. This is a backend-centric web application — no frontend framework, no build tooling, no SPA router.

### Starter Options Considered

| Option | Description | Verdict |
|---|---|---|
| cargo-generate templates (thesurlydev/axum-template, etc.) | Axum + SQLx + PostgreSQL starters | Rejected — all include database layers that this project doesn't use. Would require removing more code than they provide. |
| Full-stack templates (Leptos, Yew, Svelte + Axum) | Frontend framework + Axum starters | Rejected — all include frontend frameworks. This project explicitly requires vanilla HTML/JS with no build step. |
| SaaS boilerplates (rust-saas-boilerplate) | Production Axum with auth, billing, etc. | Rejected — massive overkill. Includes JWT auth, Stripe, user management — all out of scope. |
| Manual project setup (`cargo init` + dependencies) | Start from `cargo init`, add dependencies manually | **Selected** — the project's constraints (no database, no frontend framework, no auth, vanilla HTML) don't match any existing template. Manual setup is cleaner. |

### Selected Approach: Manual Project Setup

**Rationale:** No existing Axum starter template matches this project's constraints. Every evaluated template includes at least one major component (database, frontend framework, auth) that would need to be stripped out. Starting from `cargo init` with carefully selected dependencies gives a cleaner foundation with zero unused code.

**Initialization Command:**

```bash
cargo init julia-merit
```

**Version Updates from Technical Spec:**

The technical spec lists Axum 0.7 and reqwest 0.12. Current stable versions are newer:

| Crate | Tech Spec Version | Current Stable | Recommendation |
|---|---|---|---|
| axum | 0.7 | 0.8.8 | **Use 0.8** — current stable, path syntax `/{id}` instead of `/:id`, async_trait removal |
| tokio | 1 (full) | 1.47 | **Use 1 (full)** — semver-compatible, no change needed |
| reqwest | 0.12 (json) | 0.13 | **Use 0.13** — current stable |
| serde / serde_json | 1 | 1 | **Use 1** — no change |
| tower-http | 0.5 | 0.6 | **Use 0.6** — compatible with axum 0.8 |
| hmac + sha2 | 0.12 / 0.10 | Verify | Verify current versions — these are stable and rarely break |
| base64 | 0.22 | Verify | Verify current version |
| chrono | 0.4 | 0.4 | **Use 0.4** — no change |
| dotenvy | 0.15 | Verify | Verify current version |
| tracing + tracing-subscriber | — | Latest | **Add** — standard Rust structured logging for subsystem attribution (NFR49) |
| anyhow | 1 | 1 | **Use 1** — no change |

**Architectural Decisions Made by This Approach:**

**Language & Runtime:**
- Rust (stable toolchain), async via Tokio
- No nightly features required

**Styling Solution:**
- Tailwind CSS via CDN `<script>` tag — no build step, no PostCSS, no purging in v1

**Build Tooling:**
- `cargo build` — standard Rust toolchain, no additional build tools
- Frontend served as static files embedded in or alongside the binary

**Testing Framework:**
- Rust's built-in `#[cfg(test)]` + `#[tokio::test]` for async tests
- No additional test framework needed for v1

**Code Organization (Modular Directory Structure):**

```
julia-merit/
├── Cargo.toml
├── .env
├── prompts/
│   └── invoice_extraction.txt
├── frontend/
│   └── index.html
├── src/
│   ├── main.rs                    # Startup orchestration only
│   ├── config.rs                  # AppConfig { server, extraction, merit }
│   ├── errors.rs                  # AppError wraps domain errors → IntoResponse
│   ├── types.rs                   # Shared: InvoiceType, Currency, CountryCode
│   │
│   ├── extraction.rs              # Trait + re-exports
│   ├── extraction/
│   │   ├── anthropic.rs           # Anthropic Claude implementation
│   │   ├── error.rs               # ExtractionError (wraps reqwest, serde, etc.)
│   │   └── types.rs               # ExtractedInvoice domain model
│   │
│   ├── merit.rs                   # Trait + re-exports
│   ├── merit/
│   │   ├── client.rs              # HTTP impl + HMAC signing (internal)
│   │   ├── error.rs               # MeritError (wraps reqwest, parsing, etc.)
│   │   ├── types.rs               # SalesInvoice, PurchaseInvoice, etc.
│   │   └── tax_cache.rs           # Tax rate cache + startup fetch
│   │
│   ├── mapping.rs                 # ExtractedInvoice → MeritPayload + MappingError
│   │
│   └── handlers.rs                # All route handlers (split when needed)
│
└── tests/
    ├── extraction/
    │   ├── anthropic_test.rs
    │   └── mock_provider_test.rs
    ├── merit/
    │   ├── client_test.rs
    │   └── tax_cache_test.rs
    └── integration/
        ├── parse_flow_test.rs
        └── submit_flow_test.rs
```

**Structural Invariant (enforce from day one):**
```
extraction → types (NEVER imports merit)
merit → types (NEVER imports extraction)
mapping → extraction/types, merit/types, types (+ tax resolver fn param)
handlers → extraction, merit, mapping, types, errors
main.rs → everything (wires it together)
```

Everything else — file count, naming, whether handlers stays one file or splits — is adjustable. The dependency flow is the thing to protect.

**Modularity Principles:**

| Addition | Where it goes | What you touch |
|---|---|---|
| New AI provider (OpenAI) | `extraction/openai.rs` + implement trait | 1 new file, swap in `main.rs` |
| New Merit endpoint | `merit/client.rs` + new type in `merit/types.rs` | 2 files in same directory |
| New API route | `handlers.rs` (or split to `handlers/` when needed) | 1 file |
| Add persistence | New `storage/` directory | 0 existing files touched |
| Add auth middleware | New `middleware/` directory | 1 line in router setup |
| New invoice type | `merit/types.rs` + `mapping.rs` | 2 files |

**Development Experience:**
- `cargo run` for development
- `cargo watch -x run` for auto-reload (optional dev dependency)
- No hot module replacement (vanilla HTML — just refresh the browser)

**Note:** Project initialization (`cargo init` + Cargo.toml setup + directory structure) should be the first implementation story.

## Core Architectural Decisions

### Decision Priority Analysis

**Critical Decisions (Block Implementation):**
- Data validation strategy (where business rules live)
- Decimal precision for financial amounts
- Error response format (frontend-backend contract)
- AI extraction return type (resolved in context analysis: domain model)
- Trait contracts for provider abstraction boundaries

**Important Decisions (Shape Architecture):**
- API credential storage pattern
- Logging strategy and log-level discipline
- Frontend-to-backend communication pattern
- Static asset serving strategy

**Deferred Decisions (Post-MVP):**
- Database/persistence (deferred until "recent submissions" feature)
- Authentication (deferred until deployment outside private network)
- Tax cache refresh mechanism (deferred — restart is acceptable for v1)
- Single-file deployment via rust-embed (deferred — filesystem serving is sufficient)

### Data Architecture

**Validation Strategy:** Validate in the mapping module as a distinct phase before transformation.

Pipeline: `extract → validate(extracted) → transform(valid_extracted) → MeritPayload`

- `validate()` returns `Validation(Vec<FieldError>)` for incomplete/invalid extraction results
- `transform()` is nearly infallible given valid input — `Transform(...)` variant for unexpected structural issues
- Co-locates business rules with Merit knowledge, keeps handlers thin
- Separable for testing: validation logic testable independently from transformation

**Decimal Precision:** `rust_decimal::Decimal` for all financial amounts.

- Parse AI-extracted amount strings directly via `Decimal::from_str` — never through intermediate `f64`. Document this rule in extraction module.
- Explicit precision helpers in transform:
  - `to_merit_amount(d).round_dp(2)` for `Decimal 18.2` fields (amounts, totals)
  - `to_merit_price(d).round_dp(7)` for `Decimal 18.7` fields (prices)
- Called explicitly in `transform()` — precision contract visible in code, not hidden in serde derives
- Rationale: Financial correctness by construction, not by luck

### Authentication & Security

**No user authentication in v1.** Private network deployment is the security boundary.

**API Credential Storage:** `secrecy::Secret<String>` for all API credentials (Merit API ID, Merit API key, Anthropic API key).

- `expose_secret()` called only in client implementations at the HTTP boundary — credentials are opaque everywhere else
- Startup validation: parse and validate credential format at boot, fail fast with clear error. Never panic mid-request on malformed key.
- Accidental `{:?}` logging prints `[REDACTED]` — NFR5 enforced structurally, not culturally
- Pattern:
  ```rust
  pub struct MeritConfig {
      pub base_url: String,
      pub api_id: Secret<String>,
      pub api_key: Secret<String>,
  }
  // Only client.rs calls expose_secret()
  ```

### API & Communication Patterns

**Error Response Format:** Structured envelope with optional field-level errors.

```json
{
  "code": "validation_error",
  "message": "3 fields failed validation",
  "fields": [
    { "field": "InvoiceNo", "issue": "required" },
    { "field": "TotalAmount", "issue": "invalid decimal format" }
  ]
}
```

- Error codes (v1): `validation_error`, `extraction_failed`, `merit_rejected`, `merit_unreachable`, `internal_error`
- HTTP status mapping: `validation_error` → 422, `extraction_failed` → 422, `merit_rejected` → 502, `merit_unreachable` → 502, `internal_error` → 500
- `fields` array present only for `validation_error` — absent for other codes
- `AppError` enum in `errors.rs` implements `IntoResponse`, converts from `MappingError`, `ExtractionError`, `MeritError`. Handlers return `Result<Json<T>, AppError>` — error rendering is never their concern.

**Logging Strategy:** Configurable format, disciplined log levels.

- Format: JSON in production (`LOG_FORMAT=json`), human-readable in development (default). ~10 lines of startup code using `tracing-subscriber`.
- Always log (INFO): request received (method, path), extraction result (success/fail, duration, model), Merit call result (success/fail, duration, status), startup milestones
- Never log: credentials (enforced by `Secret<T>`), full OCR text (PII), full Merit request/response bodies (financial PII)
- Log levels: INFO = happy path milestones, WARN = Merit rejections (expected failures), ERROR = unreachable/internal, DEBUG = field-level detail (extraction values, individual fields)
- Production: `RUST_LOG=info`. Development: `RUST_LOG=debug`. The DEBUG gate keeps PII out of production logs.

### Frontend Architecture

**Communication Pattern:** Thin `fetch()` wrapper in `api.js` (~20 lines).

- `apiCall(url, options)` handles response parsing, throws error envelope on non-OK responses
- Public API: `parseInvoice(file)` and `submitInvoice(type, data)`
- Callers catch thrown envelope, switch on `code`, display `fields` for validation errors
- Rationale: 3 call sites share identical error parsing — wrapper pays for itself immediately

**State management, component architecture, and routing:** Already decided in context analysis — vanilla JS state machine with 6 states, DOM show/hide, no routing library.

### Infrastructure & Deployment

**Static Asset Serving:** Filesystem via `tower-http::services::ServeDir`.

- `FRONTEND_DIR` env var, defaulting to `./frontend/`
- HTML/JS iteration without Rust recompile during development
- Deployment: copy binary + copy frontend folder
- Migration to `rust-embed` (single-file deployment) is a one-afternoon job if ever needed

**Environment Variables (complete list for v1):**

| Variable | Purpose | Required |
|---|---|---|
| MERIT_API_ID | Merit API identifier | Yes |
| MERIT_API_KEY | Merit API signing key | Yes |
| ANTHROPIC_API_KEY | AI extraction API key | Yes |
| ANTHROPIC_MODEL | AI model identifier | No (default: claude-haiku-4-5-20251001) |
| MERIT_BASE_URL | Merit API base URL | No (default: https://aktiva.merit.ee/api/v1) |
| HOST | Bind address | No (default: 0.0.0.0) |
| PORT | Listen port | No (default: 3000) |
| FRONTEND_DIR | Static assets directory | No (default: ./frontend/) |
| CORS_ORIGIN | Allowed origin for CORS | No (default: http://localhost:3000) |
| LOG_FORMAT | Log output format | No (default: human-readable; set to "json" for structured) |
| RUST_LOG | Log level filter | No (default: info) |
| PROMPT_FILE | Extraction prompt path | No (default: ./prompts/invoice_extraction.txt) |

### Trait Contracts (Provider Abstraction Boundaries)

These trait signatures are the architectural contracts — pin them before writing any implementations.

**AI Extraction Trait:**

```rust
pub struct ExtractionInput<'a> {
    pub bytes: &'a [u8],
    pub filename: Option<&'a str>,
}

#[async_trait]
pub trait InvoiceExtractor: Send + Sync {
    async fn extract(&self, input: ExtractionInput<'_>) -> Result<ExtractedInvoice, ExtractionError>;
}
```

- Accepts raw PDF bytes + optional filename (for tracing spans)
- Returns domain model (`ExtractedInvoice`), not Merit-shaped JSON
- Each provider implementation handles its own encoding and API format internally
- `Send + Sync` required for use as Axum shared state (`Arc<dyn InvoiceExtractor>`)

**Accounting Client Trait:**

```rust
#[async_trait]
pub trait AccountingClient: Send + Sync {
    async fn get_taxes(&self) -> Result<Vec<TaxEntry>, MeritError>;
    async fn submit_sales_invoice(&self, invoice: SalesInvoice) -> Result<InvoiceId, MeritError>;
    async fn submit_purchase_invoice(&self, invoice: PurchaseInvoice) -> Result<BillId, MeritError>;
}
```

- Two submission methods — precise types, no dispatch at call sites
- `get_taxes()` is called once at startup to populate the tax cache
- Tax resolution (`resolve_tax_id(percentage: Decimal) -> Option<TaxId>`) is **not** on this trait — it's pure logic over fetched data, passed as a function to the mapping module
- `Send + Sync` for shared state

**Tax Resolution (not a trait — standalone function):**

```rust
pub fn resolve_tax_id(cache: &[TaxEntry], percentage: Decimal) -> Option<TaxId>
```

- Pure function, no I/O
- Passed to mapping as a closure or function reference: `|pct| resolve_tax_id(&tax_cache, pct)`
- Mock implementations of `AccountingClient` don't need to implement resolution logic

### Decision Impact Analysis

**Implementation Sequence:**
1. Project init + Cargo.toml + directory structure
2. Config loading + startup orchestration (env vars, credential validation)
3. Merit auth + tax cache fetch (validates Merit connectivity)
4. AI extraction trait + Anthropic implementation
5. Extraction types (domain model) + mapping module (validate → transform)
6. Error types hierarchy (per-module errors → AppError → error envelope)
7. Handlers + router assembly
8. Frontend (HTML + api.js wrapper + state machine)

**Cross-Component Dependencies:**
- `errors.rs` depends on all domain error types — build domain errors first
- `mapping.rs` depends on both `extraction/types` and `merit/types` — build both type modules before mapping
- `handlers.rs` depends on everything — build last
- Frontend depends on error envelope format — finalize API contract before building JS error handling

## Implementation Patterns & Consistency Rules

_These patterns prevent AI agents from making inconsistent choices during implementation. Each rule addresses a specific point where two agents working on different stories could produce incompatible code._

### App State Composition

The only place concrete types appear is `main.rs`. The rest of the application sees only traits.

```rust
#[derive(Clone)]
pub struct AppState {
    pub extractor: Arc<dyn InvoiceExtractor>,
    pub accounting: Arc<dyn AccountingClient>,
    pub tax_cache: Arc<Vec<TaxEntry>>,
}
```

- `main.rs` constructs `AnthropicExtractor` and `MeritHttpClient`, wraps them in `Arc`, and assembles `AppState`
- Handlers receive `State<AppState>` from Axum — never construct clients themselves
- No other module imports `AnthropicExtractor` or `MeritHttpClient` directly

### Naming Patterns

**Rust Code (backend):**

| Element | Convention | Example |
|---|---|---|
| Modules | snake_case | `extraction`, `merit`, `tax_cache` |
| Files | snake_case | `anthropic.rs`, `client.rs` |
| Structs | PascalCase | `SalesInvoice`, `ExtractedInvoice`, `AppConfig` |
| Enums | PascalCase, variants PascalCase | `InvoiceType::Sales`, `MeritError::Rejected` |
| Functions | snake_case | `resolve_tax_id`, `to_merit_amount` |
| Constants | SCREAMING_SNAKE_CASE | `MAX_PDF_SIZE`, `DEFAULT_PORT` |
| Trait names | PascalCase, noun/adjective | `InvoiceExtractor`, `AccountingClient` |
| Error types | PascalCase + Error suffix | `ExtractionError`, `MeritError`, `MappingError` |

**JavaScript (frontend):**

| Element | Convention | Example |
|---|---|---|
| Files | snake_case | `api.js`, `state.js`, `form.js` |
| Functions | camelCase | `parseInvoice`, `submitInvoice`, `updateFormField` |
| Constants | SCREAMING_SNAKE_CASE | `API_BASE`, `SUCCESS_DISPLAY_MS` |
| DOM IDs | kebab-case | `drop-zone`, `invoice-form`, `status-banner` |
| CSS classes | Tailwind utilities only | No custom class names in v1 |

**API Endpoints:**

| Pattern | Convention | Example |
|---|---|---|
| Base path | `/api/` prefix | `/api/parse`, `/api/submit/sales` |
| Resource naming | lowercase, no plurals | `/api/submit/sales` not `/api/submissions` |
| Path parameters | `{param}` (Axum 0.8) | `/api/submit/{type}` |

**JSON Field Naming:**

| Context | Convention | Example |
|---|---|---|
| API responses (backend → frontend) | snake_case | `{ "invoice_type": "sales", "bill_id": "..." }` |
| Merit payloads (backend → Merit) | PascalCase (Merit's convention) | `{ "InvoiceNo": "...", "DocDate": "..." }` |
| Extraction output (AI → backend) | snake_case | `{ "invoice_number": "...", "total_amount": "..." }` |

Rule: snake_case is the application's convention. PascalCase only appears in Merit payload types (because Merit's API requires it). Serde `#[serde(rename)]` handles the boundary.

### Structure Patterns

**Where things go:**

| Thing | Location | Rule |
|---|---|---|
| Unit tests | Inline `#[cfg(test)] mod tests` in each source file | Co-located, not separate files |
| Integration tests | `tests/` directory, mirroring source structure | Separate files per module |
| Config defaults | `config.rs` as constants | Not scattered across modules |
| Error types | `extraction/error.rs`, `merit/error.rs`, `mapping.rs` | Per-module, never in `errors.rs` (which only wraps) |
| Type conversions | `From` impls on the target type | `impl From<ExtractionError> for AppError` in `errors.rs` |
| Trait definitions | Module entry file (`extraction.rs`, `merit.rs`) | Not in `types.rs` or `mod.rs` |
| Shared domain types | `types.rs` at crate root | Not duplicated across modules |

**File size rule:** If any file exceeds ~300 lines, it's a signal to split. Not a hard rule — some files (like `merit/types.rs` with two invoice schemas) will naturally be larger.

### Format Patterns

**API Success Responses:**

```json
// POST /api/parse — extraction result
{
  "invoice_type": "sales",
  "data": { /* ExtractedInvoice fields */ }
}

// POST /api/submit/{type} — submission result
{
  "invoice_id": "ABC-123",    // for sales
  "bill_id": "DEF-456"        // for purchase
}

// GET /api/health — liveness
{ "status": "ok" }

// GET /api/ready — readiness
{ "status": "ready", "tax_rates_loaded": 5 }
```

**API Error Responses:** (decided in step 4)

```json
{
  "code": "validation_error",
  "message": "3 fields failed validation",
  "fields": [{ "field": "InvoiceNo", "issue": "required" }]
}
```

**Date Formats:**

| Context | Format | Example |
|---|---|---|
| AI extraction output | ISO 8601 or human-readable (AI's choice) | `"2026-03-30"` or `"30.03.2026"` |
| Domain model (`ExtractedInvoice`) | `chrono::NaiveDate` | Parsed from whatever AI returns |
| Merit API payloads | `yyyyMMddHHmmss` | `"20260330000000"` |
| Frontend display | `YYYY-MM-DD` (HTML date input native format) | `"2026-03-30"` |
| API responses (backend → frontend) | `YYYY-MM-DD` string | `"2026-03-30"` |

Rule: Dates are `NaiveDate` internally. Format conversion happens at boundaries only — in extraction (parse AI output), in Merit types (serialize to Merit format), and in API responses (serialize to ISO string).

**Decimal Formatting:**

| Context | Format | Example |
|---|---|---|
| AI extraction output | String | `"1234.56"` |
| Domain model | `rust_decimal::Decimal` | Parsed via `Decimal::from_str` |
| Merit payload amounts | `Decimal` rounded to 2dp | `1234.56` |
| Merit payload prices | `Decimal` rounded to 7dp | `15.0000000` |
| API responses to frontend | Number (serde default) | `1234.56` |
| Frontend display | Locale-formatted string | `"1 234,56"` (optional, can defer) |

### Process Patterns

**Error Handling Flow:**

```
ExtractionError ─┐
MeritError ──────┤──→ AppError ──→ IntoResponse ──→ JSON error envelope
MappingError ────┘
```

- Each module defines its own error type with `thiserror`
- `AppError` in `errors.rs` wraps all domain errors via `From` impls
- `IntoResponse` on `AppError` produces the JSON error envelope with correct HTTP status
- Handlers never construct error responses — they return `Result<Json<T>, AppError>`

**Handler Pattern (all handlers follow this shape):**

```rust
pub async fn parse_invoice(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<ParseResponse>, AppError> {
    let bytes = extract_pdf_bytes(&mut multipart).await?;
    let input = ExtractionInput { bytes: &bytes, filename: None };
    let extracted = state.extractor.extract(input).await?;
    Ok(Json(ParseResponse { invoice_type: extracted.invoice_type, data: extracted }))
}
```

- Extract input from Axum types
- Call domain logic (trait methods on `AppState`)
- Return `Result` — let `AppError` handle all error conversion
- No business logic in handlers — they are orchestrators only

**Startup Sequence Pattern:**

```rust
// main.rs — this exact order
let config = AppConfig::load()?;                    // 1. Load env vars
let accounting = MeritHttpClient::new(&config.merit); // 2. Construct clients
let tax_cache = accounting.get_taxes().await?;       // 3. Fetch tax cache (can fail)
let prompt = load_prompt(&config.prompt_file)?;      // 4. Load prompt (can fail)
let extractor = AnthropicExtractor::new(&config.extraction, prompt);
let state = AppState { /* ... */ };                  // 5. Assemble state
// 6. Build router, start server
```

If step 3 or 4 fails, the application logs the error and exits. No partial startup.

**Frontend State Transitions:**

```
// Only these transitions are valid:
upload       → extracting     (valid PDF dropped)
extracting   → review         (extraction succeeded, pre-filled or manual)
review       → submitting     (submit clicked)
submitting   → success        (Merit returned success)
submitting   → review         (Merit returned error — form preserved)
success      → upload         (3-second timer)
upload       ← any error      (file validation error, stays in upload)
```

- State stored as a single string variable
- Transition function validates the transition is legal
- Each state maps to a DOM section toggled via `hidden` class
- No state can transition to itself (no re-render without actual state change)

### Enforcement Guidelines

**All AI agents implementing stories MUST:**

1. Follow the dependency flow invariant: `extraction` and `merit` never import each other
2. Use `AppState` for all shared dependencies — never construct clients in handlers
3. Return `Result<Json<T>, AppError>` from all handlers — never construct HTTP responses for errors
4. Use `Decimal::from_str` for financial amounts — never parse through `f64`
5. Use `Secret<String>` for credentials — never use bare `String` for API keys
6. Put unit tests inline (`#[cfg(test)]`), integration tests in `tests/`
7. Log at the correct level: INFO for milestones, WARN for expected failures, ERROR for unexpected, DEBUG for field-level detail
8. Use snake_case for all application JSON — PascalCase only in Merit payload types via serde rename

**Anti-Patterns (never do this):**

| Anti-Pattern | Why | Do This Instead |
|---|---|---|
| `println!()` for logging | Not structured, no levels | `tracing::info!()` |
| `f64` for money | Floating point imprecision | `rust_decimal::Decimal` |
| `String` for API keys | Can be accidentally logged | `Secret<String>` |
| Import `AnthropicExtractor` in handler | Couples to concrete type | Use `state.extractor` (trait object) |
| `unwrap()` in handler code | Panics on bad input | Return `AppError` via `?` |
| Construct JSON error in handler | Inconsistent error format | Return `Err(AppError::...)` |
| Hardcode Merit field names in frontend | Coupling not documented | Use constants or comments referencing Merit API |
| `fetch()` directly in frontend event handlers | Duplicated error parsing | Use `api.js` wrapper |

## Project Structure & Boundaries

### Complete Project Directory Structure

```
julia-merit/
├── Cargo.toml                     # Dependencies + build config
├── .env                           # Local env vars (git-ignored)
├── .env.example                   # Template with all vars documented
├── .gitignore
├── README.md                      # Build, run, deploy, architecture overview
│
├── prompts/
│   └── invoice_extraction.txt     # Externalized AI extraction prompt
│
├── frontend/
│   ├── index.html                 # Single-page UI (all states)
│   └── api.js                     # Thin fetch() wrapper
│
├── src/
│   ├── main.rs                    # Startup orchestration, router assembly
│   ├── config.rs                  # AppConfig { server, extraction, merit }
│   ├── errors.rs                  # AppError enum, From impls, IntoResponse
│   ├── types.rs                   # InvoiceType, Currency, CountryCode
│   │
│   ├── extraction.rs              # InvoiceExtractor trait, re-exports
│   ├── extraction/
│   │   ├── anthropic.rs           # AnthropicExtractor implementation
│   │   ├── error.rs               # ExtractionError (wraps reqwest, serde)
│   │   └── types.rs               # ExtractedInvoice, ExtractionInput
│   │
│   ├── merit.rs                   # AccountingClient trait, re-exports
│   ├── merit/
│   │   ├── client.rs              # MeritHttpClient + HMAC signing (internal)
│   │   ├── error.rs               # MeritError (wraps reqwest, response parsing)
│   │   ├── types.rs               # SalesInvoice, PurchaseInvoice, TaxEntry, etc.
│   │   └── tax_cache.rs           # resolve_tax_id(), TaxCache type alias
│   │
│   ├── mapping.rs                 # validate() → transform() + MappingError
│   │
│   └── handlers.rs                # parse_invoice, submit_invoice, health, ready
│
└── tests/
    ├── extraction/
    │   ├── anthropic_test.rs      # Real prompt + mock HTTP responses
    │   └── mock_provider_test.rs  # Mock InvoiceExtractor for handler tests
    ├── merit/
    │   ├── client_test.rs         # HMAC signing, response parsing, error handling
    │   └── tax_cache_test.rs      # Tax resolution, edge cases (duplicate %, missing)
    └── integration/
        ├── parse_flow_test.rs     # Upload PDF → extraction → response
        └── submit_flow_test.rs    # Submit payload → Merit mock → response
```

### Requirements to Structure Mapping

**FR Category → Module Mapping:**

| FR Category | FRs | Primary Module | Supporting Modules |
|---|---|---|---|
| PDF Upload & Input | FR1-5 | `handlers.rs` (multipart extraction) | `frontend/index.html` (drop zone) |
| AI Extraction | FR6-13 | `extraction/` | `prompts/`, `extraction/types.rs` |
| PDF Verification | FR14-16 | `frontend/index.html` (iframe/embed) | — (purely frontend) |
| Invoice Form | FR17-31 | `frontend/index.html` (form logic) | `types.rs` (InvoiceType) |
| Invoice Submission | FR32-37 | `handlers.rs` → `mapping.rs` → `merit/` | `merit/types.rs`, `merit/client.rs` |
| Error Handling | FR38-42 | `errors.rs` (AppError → envelope) | `merit/error.rs`, `extraction/error.rs` |
| Tax Rate Resolution | FR43-48 | `merit/tax_cache.rs` | `merit/client.rs` (get_taxes), `mapping.rs` (resolve fn) |
| Operational Diagnostics | FR49-52 | `handlers.rs` (health/ready) | `main.rs` (startup logging) |

**Cross-Cutting Concerns → Location:**

| Concern | Location |
|---|---|
| Error type hierarchy | `extraction/error.rs`, `merit/error.rs`, `mapping.rs` → `errors.rs` |
| Credential management | `config.rs` (Secret<String>), consumed in `extraction/anthropic.rs` + `merit/client.rs` |
| Structured logging | Every module via `tracing` macros. Format configured in `main.rs` |
| Startup sequencing | `main.rs` exclusively — load config → fetch taxes → load prompt → assemble state |

### Architectural Boundaries

**API Boundaries (backend HTTP surface):**

| Endpoint | Handler | Calls | Returns |
|---|---|---|---|
| `POST /api/parse` | `handlers::parse_invoice` | `InvoiceExtractor::extract` | `ParseResponse` or error envelope |
| `POST /api/submit/{type}` | `handlers::submit_invoice` | `mapping::validate` → `mapping::transform` → `AccountingClient::submit_*` | `SubmitResponse` or error envelope |
| `GET /api/health` | `handlers::health` | Nothing | `{ "status": "ok" }` |
| `GET /api/ready` | `handlers::ready` | Checks `tax_cache` is populated | `{ "status": "ready", "tax_rates_loaded": N }` |
| `GET /*` | `ServeDir` | Filesystem | Static files from `FRONTEND_DIR` |

**Module Boundaries (what imports what):**

```
                    ┌──────────┐
                    │  main.rs │  ← only place concrete types appear
                    └────┬─────┘
                         │ constructs & wires
            ┌────────────┼────────────┐
            ▼            ▼            ▼
     ┌────────────┐ ┌─────────┐ ┌──────────┐
     │ extraction  │ │  merit  │ │ handlers │
     │ (trait +    │ │ (trait +│ │ (routes) │
     │  anthropic) │ │ client) │ └────┬─────┘
     └──────┬─────┘ └────┬────┘      │
            │             │           │ calls
            │             │     ┌─────┴──────┐
            │             │     │  mapping.rs │
            │             │     └──┬──────┬──┘
            │             │        │      │
            ▼             ▼        ▼      ▼
         ┌─────────────────────────────────┐
         │           types.rs              │  ← leaf module
         │  (InvoiceType, Currency, etc.)  │
         └─────────────────────────────────┘
```

- Arrows point downward only — no circular dependencies
- `extraction` and `merit` never import each other
- `mapping` imports types from both `extraction` and `merit` but not their implementations
- `handlers` orchestrates everything but contains no business logic

**External Integration Points:**

| Integration | Module | Protocol | Auth |
|---|---|---|---|
| Anthropic Claude API | `extraction/anthropic.rs` | HTTPS POST, JSON | Bearer token (`ANTHROPIC_API_KEY`) |
| Merit Aktiva API | `merit/client.rs` | HTTPS POST, JSON, HMAC-signed | Query string (apiId + timestamp + signature) |
| Browser (frontend) | `handlers.rs` + `ServeDir` | HTTP, multipart + JSON | None (private network) |

### Data Flow

**Happy Path: Upload → Extract → Review → Submit**

```
Browser                    Backend                      External APIs
  │                          │                              │
  │─── POST /api/parse ─────▶│                              │
  │    (multipart: PDF)      │                              │
  │                          │── validate PDF magic bytes   │
  │                          │── base64 encode PDF          │
  │                          │─── POST /v1/messages ───────▶│ Anthropic
  │                          │◀── JSON (extracted fields) ──│
  │                          │── parse → ExtractedInvoice   │
  │◀── JSON (ParseResponse)──│                              │
  │                          │                              │
  │  [User reviews form]     │                              │
  │                          │                              │
  │─── POST /api/submit/X ──▶│                              │
  │    (JSON: invoice data)  │                              │
  │                          │── validate(extracted)        │
  │                          │── transform(valid) + tax_fn  │
  │                          │── sign request (HMAC)        │
  │                          │─── POST /v1/sendinvoice ────▶│ Merit
  │                          │◀── JSON (InvoiceId) ────────│
  │◀── JSON (SubmitResponse)─│                              │
  │                          │                              │
  │  [Display ID, auto-clear]│                              │
```

### Development Workflow

**Local Development:**
```bash
# Terminal 1: Backend with auto-reload
cargo watch -x run            # Serves API + static files on :3000

# Edit frontend/index.html → refresh browser
# Edit src/*.rs → cargo-watch rebuilds automatically
```

**Build & Deploy:**
```bash
cargo build --release         # Produces single binary
# Copy to server:
scp target/release/julia-merit server:/app/
scp -r frontend/ server:/app/frontend/
scp -r prompts/ server:/app/prompts/
scp .env server:/app/.env     # Or configure env vars directly
# Run:
ssh server 'cd /app && ./julia-merit'
```

**Testing:**
```bash
cargo test                    # All unit + integration tests
cargo test --test extraction  # Just extraction tests
cargo test --test integration # Just integration tests
```

## Architecture Validation Results

### Coherence Validation

**Decision Compatibility:** Pass

All technology choices are compatible:
- Axum 0.8 + Tokio 1.x + tower-http 0.6 — confirmed compatible ecosystem
- reqwest 0.13 uses Tokio runtime — no runtime conflict
- rust_decimal serializes via serde — integrates cleanly with Axum JSON responses
- secrecy implements Zeroize + custom Debug — works with tracing's `?` formatting
- chrono NaiveDate + serde — standard serialization, no conflicts

No contradictory decisions found. The domain model decision (extraction returns `ExtractedInvoice`, not Merit JSON) is consistently followed through the mapping module, handler pattern, and data flow diagram.

**Pattern Consistency:** Pass

- Naming conventions are consistent: snake_case for Rust + app JSON, PascalCase only at Merit boundary via serde rename
- Error handling follows one pattern everywhere: per-module error → `From` impl → `AppError` → `IntoResponse`
- Handler pattern is uniform: extract input → call domain logic → return `Result<Json<T>, AppError>`
- Frontend follows one pattern: `api.js` wrapper → catch envelope → switch on `code`

**Structure Alignment:** Pass

- Directory structure maps 1:1 to architectural components
- Module boundaries enforce the dependency flow invariant
- Test structure mirrors source structure
- No orphan directories or files without a clear owner

### Requirements Coverage Validation

**Functional Requirements Coverage:**

| FR Category | FRs | Architectural Support | Status |
|---|---|---|---|
| PDF Upload & Input | FR1-5 | Axum multipart extractor (10MB limit), PDF magic byte validation, frontend drop zone | Covered |
| AI Extraction | FR6-13 | `InvoiceExtractor` trait, `ExtractionInput`, `ExtractedInvoice` domain model, externalized prompt, schema validation of AI output | Covered |
| PDF Verification | FR14-16 | Frontend blob URL, split-screen layout (purely UX, no backend architecture needed) | Covered |
| Invoice Form | FR17-31 | Frontend state machine, `InvoiceType` enum, form-to-JSON construction | Covered |
| Invoice Submission | FR32-37 | `AccountingClient` trait, `mapping::validate` → `mapping::transform`, HMAC signing | Covered |
| Error Handling | FR38-42 | `AppError` → error envelope with `code` + `fields`, Merit response body parsing, form data preservation (frontend state) | Covered |
| Tax Rate Resolution | FR43-48 | `get_taxes()` at startup, `resolve_tax_id()` standalone fn, readiness endpoint, multiple-match presentation | Covered |
| Operational Diagnostics | FR49-52 | tracing with subsystem spans, health/ready endpoints, startup logging | Covered |

**All 52 FRs have architectural support.** No gaps found.

**Non-Functional Requirements Coverage:**

| NFR Category | NFRs | Architectural Support | Status |
|---|---|---|---|
| Performance (NFR1-4) | 15s extraction, 5s submit, 2s load | Async I/O (Tokio), per-service timeouts, static file serving, Tailwind CDN | Covered |
| Security (NFR5-9) | Credentials, PDF handling, network, CORS, HTTPS | `Secret<String>`, in-memory PDF, CORS config, env vars | Covered |
| Scalability (NFR10-13) | Stateless, concurrent, no global mutable state | `Arc<T>` shared state, read-only tax cache, async handlers | Covered |
| Accessibility (NFR14-18) | WCAG A, keyboard, semantic HTML, ARIA | Frontend responsibility — architecture doesn't constrain. UX spec provides guidance | Covered (frontend) |
| Integration (NFR19-23) | Provider-agnostic, self-contained, timeouts, rate limits | Trait boundaries, per-module errors, timeout config, rate limit logging | Covered |
| Maintainability (NFR24-28) | Single binary, cargo build, clean modules, externalized prompt, README | Directory structure, config.rs, prompts/, deployment workflow | Covered |

**All 28 NFRs have architectural support.** No gaps found.

### Implementation Readiness Validation

**Decision Completeness:** Pass

- All critical decisions documented with specific crate versions
- Trait signatures pinned with exact Rust code
- Error envelope format defined with JSON examples
- Env var list complete with defaults
- Implementation sequence ordered by dependency

**Structure Completeness:** Pass

- Every source file listed with its responsibility
- Test files mapped to source modules
- Configuration files (.env, .env.example, .gitignore) included
- Frontend files (index.html, api.js) specified
- Deployment artifacts (prompts/, frontend/) documented

**Pattern Completeness:** Pass

- 8 enforcement rules for AI agents
- 8 anti-patterns with alternatives
- Concrete code examples for handler pattern, startup sequence, state transitions
- Naming tables for Rust, JS, API, and JSON conventions

### Gap Analysis Results

**Critical Gaps:** None found

**Important Gaps (addressable but not blocking):**

| Gap | Impact | Recommendation |
|---|---|---|
| `ExtractedInvoice` fields not enumerated | AI agent implementing extraction types must infer from PRD FR8 + Merit types | Low risk — the PRD field list is comprehensive and the domain model follows naturally from it. Defer to implementation. |
| No explicit timeout values in config | Architecture says "per-service timeout" but doesn't specify defaults | Add to env vars: `EXTRACTION_TIMEOUT_SECS=15`, `MERIT_TIMEOUT_SECS=5`. Low risk — sensible defaults exist in PRD NFR1/NFR3. |
| Frontend JS file organization not fully specified | `api.js` is defined, but form logic, state machine, and DOM manipulation code location unclear | For v1 with a single `index.html`, inline `<script>` or a single `app.js` alongside `api.js` is sufficient. Split when frontend grows. |

**Deferred Gaps (post-MVP by design):**

| Gap | Deferred To | Rationale |
|---|---|---|
| No persistence layer | Post-MVP (recent submissions feature) | No database needed in v1 — all state ephemeral |
| No authentication | Post-MVP (public network deployment) | Private network is v1 security boundary |
| No tax cache refresh | Post-MVP | Restart is acceptable for single-user tool |
| No idempotency on Merit submissions | Documented as domain risk | Merit has no idempotency keys — no architectural fix available |

### Architecture Completeness Checklist

**Requirements Analysis**

- [x] Project context thoroughly analyzed (52 FRs, 28 NFRs catalogued)
- [x] Scale and complexity assessed (low-medium)
- [x] Technical constraints identified (26 constraints in table)
- [x] Cross-cutting concerns mapped (12 concerns with strategies)

**Architectural Decisions**

- [x] Critical decisions documented with versions (Axum 0.8, reqwest 0.13, rust_decimal, secrecy)
- [x] Technology stack fully specified (12 env vars, all crate versions)
- [x] Integration patterns defined (trait boundaries, error envelope, data flow)
- [x] Performance considerations addressed (async I/O, per-service timeouts)
- [x] Trait contracts pinned (InvoiceExtractor, AccountingClient, resolve_tax_id)

**Implementation Patterns**

- [x] Naming conventions established (Rust, JS, API, JSON)
- [x] Structure patterns defined (where tests go, where errors go, where types go)
- [x] Communication patterns specified (error envelope, api.js wrapper)
- [x] Process patterns documented (handler shape, startup sequence, state machine)
- [x] Enforcement rules and anti-patterns listed

**Project Structure**

- [x] Complete directory structure defined (20 files)
- [x] Component boundaries established (dependency flow diagram)
- [x] Integration points mapped (3 external, 5 internal API endpoints)
- [x] Requirements to structure mapping complete (all 8 FR categories mapped)
- [x] Data flow diagram with happy path

### Architecture Readiness Assessment

**Overall Status:** READY FOR IMPLEMENTATION

**Confidence Level:** High

**Key Strengths:**
1. Dependency flow invariant is clearly stated and enforceable — the single most important structural decision
2. Trait contracts are pinned with exact Rust signatures — no ambiguity for implementers
3. Error handling is end-to-end: per-module errors → AppError → IntoResponse → JSON envelope → frontend code switch
4. Every FR maps to a specific module — no orphan requirements
5. Conscious trade-offs are documented (tax cache staleness, duplicate submission risk, frontend coupling) — future developers know what was intentional vs. what was missed
6. Anti-patterns list prevents common implementation mistakes

**Areas for Future Enhancement:**
- `ExtractedInvoice` field enumeration (can be derived from PRD during implementation)
- Frontend file organization beyond `api.js` (will emerge naturally during build)
- Timeout env vars (add during config implementation)
- Tax cache refresh mechanism (v2)
- Persistence layer (post-MVP)

### Implementation Handoff

**AI Agent Guidelines:**

- Follow all architectural decisions exactly as documented
- Use implementation patterns consistently across all components
- Respect the dependency flow invariant — `extraction` and `merit` never import each other
- Use `AppState` for all shared dependencies — concrete types only in `main.rs`
- Return `Result<Json<T>, AppError>` from all handlers
- Refer to this document for all architectural questions

**First Implementation Priority:**

```bash
cargo init julia-merit
```

Then: set up `Cargo.toml` with all dependencies at specified versions, create directory structure, implement `config.rs` with `AppConfig` + `Secret<String>`, and validate startup with `cargo run`.
