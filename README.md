# Julia-Merit

Rust web application that automates invoice data extraction and submission to [Merit Aktiva](https://www.merit.ee/) accounting software.

Upload a PDF invoice, AI extracts structured data, review/correct in a split-screen form, submit to Merit with one click.

## How It Works

```
PDF upload → AI extraction (Gemini / Claude) → extracted JSON → user review form → Merit Aktiva API
```

- **AI extraction** via a pluggable provider (Google Gemini by default, Anthropic Claude optional) — handles Estonian, German, Latvian, Lithuanian invoices
- **Split-screen UI** — PDF viewer on the left, editable form on the right
- **Merit integration** — HMAC-SHA256 signed requests, tax rate cache, sales & purchase invoices
- **Single binary** — Rust backend (Axum) serves both the API and vanilla HTML/JS frontend

## Tech Stack

- **Backend:** Rust, Axum 0.8, reqwest, tokio
- **Frontend:** Vanilla HTML/JS, Tailwind CSS (CDN)
- **AI:** Pluggable extraction behind a trait — Google Gemini (default) or Anthropic Claude
- **Accounting:** Merit Aktiva REST API

## Setup

```bash
cp .env.example .env
# Fill in: MERIT_API_ID, MERIT_API_KEY, and one AI key (GEMINI_API_KEY or ANTHROPIC_API_KEY)
```

## Build & Run

```bash
cargo build --release
cargo run --release
# Open http://localhost:3000
```

## API

| Method | Path | Purpose |
|--------|------|---------|
| POST | `/api/parse` | Upload PDF, extract invoice via AI |
| POST | `/api/submit/sales` | Submit sales invoice to Merit |
| POST | `/api/submit/purchase` | Submit purchase invoice to Merit |
| GET | `/api/health` | Liveness check |
| GET | `/api/ready` | Readiness (tax cache loaded) |

## Project Structure

```
src/
  main.rs              — startup, config, server
  config.rs            — .env configuration
  handlers.rs          — route handlers
  extraction/          — AI provider trait + Anthropic/Gemini implementations
  merit/               — Merit client, HMAC signing, tax cache
  mapping.rs           — extracted invoice → Merit payload
  errors.rs            — error handling
frontend/
  index.html           — single-page UI
prompts/
  invoice_extraction.txt — AI extraction prompt
```

## Configuration

All via `.env`:

| Variable | Description |
|----------|-------------|
| `MERIT_API_ID` | Merit Aktiva API ID |
| `MERIT_API_KEY` | Merit Aktiva API key |
| `GEMINI_API_KEY` | Google Gemini API key (default provider; free tier) |
| `GEMINI_MODEL` | Gemini model to use |
| `ANTHROPIC_API_KEY` | Anthropic API key (optional, paid) |
| `ANTHROPIC_MODEL` | Anthropic model to use |
| `EXTRACTION_PROVIDER` | Force a provider: `gemini` or `anthropic` (optional) |
| `HOST` | Bind address (default: 0.0.0.0) |
| `PORT` | Port (default: 3000) |
| `PROMPT_FILE` | Path to extraction prompt |
| `RUST_LOG` | Log level |

## Development Approach

This project was built **spec-first** using an AI-agent workflow: requirements,
architecture, and UX were defined as written specifications before implementation,
then code was generated and reviewed against them. The planning artifacts are kept
in the repo as a record of that process:

- [`_bmad-output/planning-artifacts/prd.md`](_bmad-output/planning-artifacts/prd.md) — product requirements (functional + non-functional)
- [`_bmad-output/planning-artifacts/architecture.md`](_bmad-output/planning-artifacts/architecture.md) — system design and implementation decisions (primary source of truth)
- [`_bmad-output/planning-artifacts/ux-design-specification.md`](_bmad-output/planning-artifacts/ux-design-specification.md) — UI/UX patterns
- [`technical_spec.md`](technical_spec.md) — Merit API, auth signing, AI integration details
- [`business_spec.md`](business_spec.md) — business context and user stories

The trait boundaries on both external integrations (AI extraction and the Merit
client) exist so the system can be tested with mocks and so providers can be
swapped without touching call sites — see `src/extraction/` and `src/merit/`.

## License

Private / proprietary.
