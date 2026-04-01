# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Julia-Merit is a Rust web application for automating invoice data extraction and submission to Merit Aktiva accounting software. Users upload PDF invoices, an AI extracts structured data, users review/correct in a split-screen form, then submit to Merit.

**Status:** Specifications complete, implementation in progress. The Rust project may not be initialized yet (`cargo init`).

## Build & Run Commands

```bash
cargo build                    # Development build
cargo build --release          # Production build
cargo run                      # Run dev server (serves frontend + API on PORT from .env)
cargo test                     # Run all tests
cargo test <test_name>         # Run a single test
cargo test --lib               # Unit tests only
cargo test --test <name>       # Specific integration test
cargo clippy                   # Lint
cargo fmt                      # Format
```

## Architecture

**Two-tier system:** Rust backend (Axum 0.8) + vanilla HTML/JS frontend (no framework, Tailwind via CDN). Single binary serves both static assets and REST API.

### Data Flow

PDF upload → `POST /api/parse` → base64 encode → Anthropic Claude API → extracted JSON → user reviews in split-screen form → `POST /api/submit/{sales|purchase}` → HMAC-SHA256 signed request → Merit Aktiva API → invoice ID returned

### Backend Module Structure (src/)

- `main.rs` — startup orchestration (config → tax cache → prompt → CORS → server)
- `config.rs` — AppConfig from `.env` via dotenvy
- `types.rs` — shared enums (InvoiceType, Currency, CountryCode)
- `errors.rs` — AppError → Axum IntoResponse
- `extraction.rs` + `extraction/` — AI provider trait + Anthropic implementation
- `merit.rs` + `merit/` — Merit client trait, HMAC signing, tax cache, types
- `mapping.rs` — ExtractedInvoice → Merit payload conversion
- `handlers.rs` — Axum route handlers

### API Routes

| Method | Path | Purpose |
|--------|------|---------|
| POST | `/api/parse` | Upload PDF, extract invoice via AI |
| POST | `/api/submit/sales` | Submit sales invoice to Merit |
| POST | `/api/submit/purchase` | Submit purchase invoice to Merit |
| GET | `/api/health` | Liveness (always responds) |
| GET | `/api/ready` | Readiness (true after tax cache populated) |
| GET | `/*` | Static frontend assets |

### Key Architectural Constraints

- **No database** — all state is ephemeral, in-memory only
- **Trait boundaries** on both external integrations (extraction + Merit client) for testability
- **Tax cache** fetched once at startup, read-only thereafter; app fails to start if Merit unreachable
- **Extraction prompt** loaded from file at startup (`PROMPT_FILE`), not compiled in
- **Merit 200+stacktrace** — always parse response body, never trust HTTP status alone
- **MERIT_API_KEY** used as raw ASCII bytes for HMAC signing (NOT base64-decoded)
- **Three-location coupling** — Merit field names appear in: backend types, frontend form, AI prompt

### Frontend

Single-page vanilla HTML/JS with 6-state machine: upload → extracting → review → submitting → success → (error). PDF displayed via blob URL (never persisted server-side). No build step.

## Specification Documents (Source of Truth)

- `_bmad-output/planning-artifacts/architecture.md` — **primary source of truth** for all implementation decisions
- `_bmad-output/planning-artifacts/prd.md` — product requirements (52 FRs, 28 NFRs)
- `_bmad-output/planning-artifacts/ux-design-specification.md` — UI/UX patterns and components
- `technical_spec.md` — Merit API details, Anthropic integration, auth signing
- `Merit_api.md` — Merit endpoint quick reference
- `business_spec.md` — business context and user stories

## Configuration

All config via `.env` (see `.env.example`). Key variables:
- `MERIT_API_ID`, `MERIT_API_KEY`, `MERIT_BASE_URL` — Merit Aktiva credentials
- `ANTHROPIC_API_KEY`, `ANTHROPIC_MODEL` — AI extraction
- `HOST`, `PORT`, `CORS_ORIGIN` — server binding
- `PROMPT_FILE` — path to extraction prompt file
- `RUST_LOG` — log level

## Testing Strategy

- Unit tests use mock implementations via trait boundaries (no real API keys needed)
- Integration tests use real credentials from `.env`
- Both extraction and Merit client have trait abstractions as test seams
- Use `#[tokio::test]` for async tests

## Build Order (Implementation Sequence)

1. Static frontend HTML/Tailwind
2. Merit auth + `GET /gettaxes` (validate signing works)
3. AI extraction + prompt tuning with real PDFs
4. Sales invoice end-to-end submission
5. Frontend form wiring (extraction → form → submit)
6. Purchase invoice submission
7. Dynamic line items (add/remove rows)
8. PDF viewer
9. Error handling polish
