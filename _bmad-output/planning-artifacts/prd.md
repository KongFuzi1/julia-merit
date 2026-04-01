---
stepsCompleted:
  - step-01-init
  - step-02-discovery
  - step-02b-vision
  - step-02c-executive-summary
  - step-03-success
  - step-04-journeys
  - step-05-domain
  - step-06-innovation
  - step-07-project-type
  - step-08-scoping
  - step-09-functional
  - step-10-nonfunctional
  - step-11-polish
  - step-12-complete
inputDocuments:
  - business_spec.md
  - technical_spec.md
  - Merit_api.md
  - business_spec_validation_report.md
  - _bmad-output/planning-artifacts/ux-design-specification.md
workflowType: 'prd'
documentCounts:
  briefs: 0
  research: 0
  brainstorming: 1
  projectDocs: 0
classification:
  projectType: web_app
  domain: general
  complexity: low-medium
  projectContext: greenfield
elicitationInsights:
  - Financial accuracy is a core design constraint (not domain compliance, but design priority)
  - Implicit operator/maintainer persona needs logging, diagnostics, key rotation NFRs
  - AI extraction has 4+ distinct failure modes requiring separate UX responses
  - No-auth is a hard deployment security prerequisite, not a feature omission
  - Auto-clear after 3s is a conscious design trade-off (v2 opportunity for submission history)
  - Keep implementation language (Rust) out of PRD — describe capabilities only
  - Merit 200+stacktrace response needs explicit error handling
  - Startup tax cache validation is an operational health NFR
  - PDF viewer needs explicit FR for rendering quality and scroll behavior
  - Acceptance criteria must include diverse real invoices, not just ideal test PDFs
  - Stories should split by technical concern, not just user-facing features
---

# Product Requirements Document - Julia-Merit

**Author:** Viktoriamedvedeva
**Date:** 2026-03-29

## Executive Summary

The Merit Aktiva Invoice Importer is a browser-based tool that replaces manual invoice data entry into Merit Aktiva accounting software. The accountant uploads a PDF invoice, the backend extracts all relevant fields via an AI service, and presents them in an editable form for verification. One click submits the invoice to Merit Aktiva. The entire workflow — upload, review, submit — completes in under one minute per invoice, reducing a 5–10 minute manual task by 80–90%.

The application targets a single user: the company accountant processing approximately 30 invoices per month — a mix of sales and purchase invoices (distinct data schemas and submission endpoints), primarily in Estonian and English. Total operational cost is under €2/month. v1 handles one invoice at a time — batch upload, email integration, and mobile access are out of scope. Invoice PDFs are processed in memory and never stored on disk or forwarded to third parties. Designed for use on a private network; no user authentication in v1.

### What Makes This Special

The accountant is the expert, not the AI. The AI is a fast typist — it reads the PDF and fills the form. The accountant verifies against the original PDF (visible alongside the form in a split-screen layout) and decides when to submit. This verification step is essential — the accountant is responsible for the accuracy of every invoice submitted to the company's accounting records. There is no learning curve: the tool mirrors what the accountant already does, just faster.

The core value is time reclaimed. A stack of 10 invoices goes from an hour-long chore to a 10-minute task. The tool is invisible — the accountant thinks about invoices, not software.

The system degrades gracefully: if AI extraction fails, the form appears empty for manual entry. If submission is rejected, the form data is preserved for correction. The accountant is never blocked and never loses work.

## Project Classification

| Attribute | Value |
|---|---|
| Project Type | Web application (browser-based, single screen) |
| Domain | General — business tools / accounting |
| Complexity | Low-medium — small scope with signed API authentication, AI extraction with multiple failure modes, and two distinct invoice schemas (sales and purchase) |
| Project Context | Greenfield — new application, no existing codebase |

## Success Criteria

### User Success

| ID | Criterion | Metric | Target |
|---|---|---|---|
| US-01 | Invoice processing time | Time from PDF upload to successful submission | Under 1 minute for clean PDFs, under 3 minutes for PDFs requiring corrections |
| US-02 | Full adoption | Percentage of invoices processed through the app vs. manual Merit entry | 100% within the first month — accountant never returns to manual entry |
| US-03 | Zero learning curve | Time for the accountant to complete the workflow on first attempt | Under 3 minutes, guided only by the UI |
| US-04 | Trust in extraction | Accountant feels confident verifying AI output against the PDF | Every extracted field is visually verifiable against the source PDF |

### Business Success

| ID | Criterion | Metric | Target |
|---|---|---|---|
| BS-01 | Time reclaimed | Monthly hours saved on invoice entry | 2–5 hours/month (from 30 invoices × 5-10 min down to 30 × ~1 min) |
| BS-02 | Error elimination | Data entry errors reaching Merit Aktiva per month | Zero — AI extraction + mandatory human review catches all errors before submission |
| BS-03 | Operational cost | Total monthly API fees (AI service + Merit) | Under €2/month at 30 invoices/month (based on current AI provider; cost varies by provider choice and volume) |

### Technical Success

| ID | Criterion | Metric | Target |
|---|---|---|---|
| TS-01 | Availability | Application accessible during working hours (09:00–18:00 EET) | No unplanned downtime during working hours |
| TS-02 | Diagnosability | Time for the maintainer to identify root cause of a failure | Under 2 hours — logs must clearly indicate which system failed (AI service, Merit API, or application) and why |
| TS-03 | Startup health | Tax rate cache validation on application start | Application warns clearly if known tax rates cannot be resolved from Merit |
| TS-04 | Graceful degradation | Application remains usable when AI extraction fails | Form appears empty for manual entry; submission still works |
| TS-05 | Code quality | Codebase readability and documentation | Any developer can build, run, and understand the project without assistance (see NFR25, NFR28) |

### Measurable Outcomes

After one month of production use:
- 30 invoices processed through the application with zero fallback to manual Merit entry
- Zero data entry errors reported
- Maintainer has not needed more than 2 hours to resolve any single issue
- Total API cost under €2

## Product Scope

### MVP - Minimum Viable Product

- Upload a single PDF invoice (sales or purchase) via browser drag-and-drop or file picker
- AI extraction of invoice fields with automatic detection of invoice type (sales vs. purchase)
- Split-screen review: original PDF visible alongside editable pre-filled form
- Add, edit, and remove invoice line items
- Submit to Merit Aktiva via signed API (sales and purchase endpoints)
- Tax rate resolution: human-readable VAT percentages mapped to Merit GUIDs
- Display Merit invoice/bill ID on successful submission
- Human-readable error messages for all failure scenarios (AI extraction, Merit rejection, network errors)
- Auto-clear after successful submission, ready for next invoice
- Startup validation of tax rate cache
- Application logs that identify which system failed and why

### Growth Features (Post-MVP)

- Recent submissions list (invoice IDs, timestamps) for reference
- PDF attachment to purchase invoices in Merit (Base64 encoded original)

### Vision (Future)

- Bulk upload: drop up to 30 PDFs at once, process sequentially with queue indicator and progress tracking
- Google Drive picker for selecting invoice PDFs directly without downloading
- Email integration: automatic ingestion of invoice PDF attachments
- Vendor/customer fuzzy matching against Merit database
- Simple authentication layer for deployment outside private networks
- Audit log of all submitted invoices

## User Journeys

### Journey 1: Julia's Invoice Day (Accountant — Happy Path)

**Julia**, the company accountant, arrives at work on Monday morning. Twelve invoice PDFs are sitting in her email inbox — a mix of purchase invoices from suppliers and sales invoices to clients. Before this tool existed, processing these meant opening each PDF, reading every field, and manually typing the data into Merit Aktiva. Twelve invoices would take her the better part of an hour.

**Opening Scene:** Julia opens the Invoice Importer in Chrome. She sees a clean drop zone — nothing else. She drags the first PDF onto the page.

**Rising Action:** Within five seconds, the screen splits: the original PDF appears on the left, and a pre-filled form appears on the right. The invoice type badge says "Purchase Invoice." Julia's eyes scan left-to-right — vendor name matches, invoice number matches, amounts match, VAT rate shows "20%" which she recognizes as correct. All required fields are filled. She doesn't touch anything.

**Climax:** Julia clicks "Submit to Merit Aktiva." A brief spinner, then a green banner: "Invoice saved to Merit Aktiva" with the Bill ID. Three seconds later, the form clears and the drop zone reappears. She drags the next PDF.

**Resolution:** Twelve invoices, eleven minutes. Julia closes the tab and moves on with her day. She doesn't think about the tool — she thinks about the fact that invoices are done and it's not even 9:15.

**Capabilities revealed:** PDF upload (drag-and-drop), AI extraction, invoice type detection, split-screen review, form pre-fill, one-click submission, Merit ID display, auto-clear and reset.

### Journey 2: The Difficult Invoice (Accountant — Edge Case)

**Opening Scene:** Julia drops a PDF from a new foreign supplier. The invoice is in German, the layout is unfamiliar, and the scan quality is mediocre.

**Rising Action:** The form appears, but several fields are wrong. The AI read the invoice number as "RE-2024-089" but the PDF clearly shows "RE-2026-089." The vendor country is blank. One of three line items has the wrong quantity — 10 instead of 100. Julia spots each error by glancing left at the PDF and right at the form.

She clicks the invoice number field, corrects the year. Selects "DE" from the country dropdown. Fixes the quantity. The form recalculates the totals automatically.

**Complication:** She clicks Submit. A red error banner appears at the top of the form: "Merit rejected the invoice: BillNo 'RE-2026-089' already exists." Julia realizes this invoice was already submitted last week by mistake. Her form data is still intact — nothing was lost.

She closes the error, changes the invoice number to include a suffix, and resubmits. This time: success. Bill ID appears.

**Resolution:** The difficult invoice took two minutes instead of thirty seconds. Still far better than the ten minutes it would have taken manually. Julia's corrections were quick because the PDF was right there — she didn't have to switch between windows or remember what she saw.

**Capabilities revealed:** AI handling of poor-quality/foreign PDFs, field-by-field correction, PDF-to-form visual verification, form data preservation on error, human-readable Merit error messages, resubmission without re-entry.

### Journey 3: Something Broke (Developer/Maintainer — Troubleshooting)

**Viktoriamedvedeva** receives a message from Julia: "The app shows an error when I try to submit. It says something about Merit rejecting the invoice but the message doesn't make sense."

**Opening Scene:** Viktoriamedvedeva opens the application logs on the server. The logs are structured and timestamped.

**Rising Action:** She finds the failed request. The log entry shows: timestamp, the endpoint called (`sendpurchinvoice`), the HTTP response status (200), and the response body — which contains a Java stacktrace instead of a normal success response. The log clearly labels this as `merit_api_error: unexpected_response_body`.

She recognizes the pattern — Merit returned 200 with a stacktrace, which means the payload was malformed. The log also shows the outgoing payload, so she can inspect what was sent. She spots the issue: a TaxId GUID that doesn't match any current tax rate. The tax cache is stale.

**Climax:** She restarts the application. On startup, the app fetches fresh tax rates from Merit and logs the resolved mappings. The log shows a new tax rate was added by Merit last week — the old cache didn't have it.

**Resolution:** Total troubleshooting time: 45 minutes. She messages Julia: "Fixed. A new tax rate was added in Merit. The app has picked it up now." Julia retries her invoice — it goes through.

**Capabilities revealed:** Structured application logs with clear error attribution (AI service vs. Merit API vs. application), request/response logging for Merit calls, startup tax cache validation, clear identification of which system failed and why.

### Journey Requirements Summary

| Journey | Key Capabilities Revealed |
|---|---|
| Happy Path | PDF upload, AI extraction, type detection, split-screen review, form pre-fill, submission, Merit ID display, auto-clear |
| Edge Case | Field correction, PDF verification, error preservation, human-readable errors, resubmission, graceful handling of poor-quality PDFs |
| Troubleshooting | Structured logs, error attribution by system, request/response logging, startup health validation, clear diagnostic path |

## Domain-Specific Requirements

### Financial Data Handling

- Invoice PDFs contain sensitive business data (vendor names, amounts, VAT numbers, bank details). PDFs are processed in memory only — never written to disk, never forwarded to third parties beyond the AI extraction service.
- API credentials (Merit and AI service) must never appear in logs, error messages, or browser responses.
- The application MUST NOT be exposed to the public internet without authentication. Deployment on a trusted private network or behind a VPN is a prerequisite for v1.

### AI Provider Independence

- The application must not be locked to a specific AI model or provider. The extraction interface is: PDF bytes → structured invoice JSON. The current implementation uses Anthropic Claude, but the module must be replaceable with any alternative (different cloud model, local LLM, custom extraction service) by modifying only the extraction module. No provider-specific assumptions may leak into other modules.
- The extraction prompt must be externalized from source code (loaded from a configuration file), versioned, and documented. The prompt defines the extraction contract: what fields are extracted, what JSON structure is returned, and how invoice type is detected.

### VAT Rate Handling

- Estonian standard VAT rates (20%, 9%, 0%) are the expected baseline. The application fetches the full tax rate list from Merit at startup and maps by percentage.
- Edge cases (reverse charge, intra-EU, exempt) may exist in the Merit tax table. The application should present all rates returned by Merit — not hardcode a fixed list. Unrecognized rates extracted by AI should be flagged for manual selection.

### Merit Aktiva Constraints

- Invoices cannot be updated after submission — only deleted and recreated. Errors in submitted data require manual correction in Merit Aktiva.
- Invoice numbering conventions are company-specific. The application passes through whatever number the AI extracts or the accountant enters — it does not generate or validate invoice numbers.
- Merit's error responses are inconsistent (200 with stacktrace, 400 with/without body, 401, 429). Each pattern requires specific handling.

### Domain Risks

| Risk | Impact | Mitigation |
|---|---|---|
| AI extracts wrong amount | Wrong figure in accounting records | Mandatory split-screen review — accountant verifies every field against PDF |
| Stale tax rate cache | Invoice rejected or booked with wrong VAT | Startup validation + clear warning if known rates are missing |
| Duplicate invoice submission | Double entry in Merit | Merit rejects duplicate BillNo/InvoiceNo — error message preserved for correction |
| Unknown VAT scenario (reverse charge, etc.) | Incorrect tax treatment | Present all Merit tax rates; don't restrict to hardcoded list |

## Web Application Specific Requirements

### Project-Type Overview

Single-page browser application with no routing. The UI is a state machine with four visual states (upload, extracting, review, success/error) that transition in place. No server-side rendering, no client-side routing library. The backend serves static frontend assets and API routes from a single process.

### Browser Support

| Browser | Support Level |
|---|---|
| Chrome | Primary — accountant's expected browser |
| Firefox | Supported |
| Safari | Supported |

No IE/Edge Legacy support. No mobile browser support in v1.

### Responsive Design

**Desktop-only for MVP.** Minimum viewport 1200px for comfortable split-screen layout. No responsive breakpoints, no mobile layout, no tablet layout.

If the window is narrower than 1200px, the layout renders tighter but does not collapse. The split-screen is essential to the verification workflow and must not be sacrificed.

**Vision:** Tablet and mobile responsive layouts for processing invoices away from the desk.

### Performance Targets

| Metric | Target |
|---|---|
| AI extraction + form display | Under 15 seconds for a 2-page PDF |
| Full workflow (upload → review → submit) | Under 1 minute |
| Merit submission response | Under 5 seconds |
| Page load (initial) | Under 2 seconds (single HTML page + Tailwind CDN) |

### Accessibility

**WCAG Level A** — pragmatic minimum for a single-user internal tool.

| Requirement | Approach |
|---|---|
| Color contrast | Minimum 4.5:1 ratio for body text, 3:1 for large text |
| Keyboard navigation | Standard tab order through all form fields, visible focus indicators |
| Form labels | Every `<input>` has a corresponding `<label>` with `for` attribute |
| Required fields | Marked with asterisk (*) — not color alone |
| Error messages | Text description, not just color |
| Semantic HTML | `<form>`, `<table>`, `<button>`, `<input>` — no `<div>` buttons |
| ARIA | `aria-live="polite"` on status banner, `aria-busy="true"` during loading states |
| Screen reader | Deferred — not a priority for v1 (single known user) |

### Implementation Considerations

- No frontend framework — vanilla HTML/JS with Tailwind CSS utility classes
- No build step for v1 — Tailwind via CDN
- State management via a single variable controlling which DOM sections are visible/hidden
- No client-side storage (localStorage, cookies) — all state is ephemeral
- PDF rendered via `<iframe>` or `<embed>` with blob URL — never stored on disk
- Backend is stateless per-request. Tax rate cache is read-only after startup (safe for concurrent access). PDF processing and AI extraction are async and non-blocking. No architectural assumptions limit the backend to a single user or single concurrent request.

## Project Scoping & Phased Development

### MVP Strategy & Philosophy

**MVP Approach:** Problem-solving MVP — the minimum that eliminates manual invoice entry and makes the accountant never go back.

**Resource Requirements:** Solo developer, building in Rust. The MVP is achievable as a single-developer project because the scope is deliberately constrained: one user, one workflow, no auth, no database, no background jobs.

**Quality Bar:** The codebase must be well-structured with clean module boundaries, descriptive naming, and comprehensive documentation. Any Rust developer should be able to build and understand the project without assistance. In particular, the AI extraction module and the Merit API client must be self-contained with no coupling to the web framework, frontend, or each other — usable as standalone libraries. The backend must be stateless and concurrency-safe — no global mutable state, no single-user assumptions, no request serialization. The API must handle concurrent requests without blocking. v1 deploys for a single user, but the backend architecture must support scaling to multiple concurrent users without refactoring.

### MVP Feature Set (Phase 1)

**Core User Journeys Supported:**
- Journey 1 (Happy Path): Full upload → extract → review → submit loop
- Journey 2 (Edge Case): Error recovery, manual correction, resubmission
- Journey 3 (Troubleshooting): Structured logs for maintainer diagnostics

**Must-Have Capabilities:**
- PDF upload (drag-and-drop + file picker)
- AI extraction with invoice type auto-detection
- Split-screen review (PDF + editable form)
- Line item add/edit/remove
- Sales and purchase invoice submission to Merit
- Tax rate resolution (percentage → Merit GUID)
- Display Merit invoice/bill ID on successful submission
- Human-readable error messages for all failure modes
- Auto-clear after successful submission, ready for next invoice
- Startup validation of tax rate cache
- Structured application logs with system attribution

**MVP Boundary:** The Growth and Vision feature lists exist so ideas aren't lost. During MVP development, any feature not listed under "Must-Have Capabilities" is out of scope — no exceptions, no "it would be easy to add." Ship MVP first, then revisit.

### Post-MVP Features

For feature phasing (Growth, Vision), see Product Scope above.

Phase 2 (Growth) is deliberately minimal. The MVP covers the complete core workflow — Growth features add convenience, not missing functionality.

### Phase 0 — Validation Experiment

Before building the full MVP, validate AI extraction accuracy by running the extraction prompt on 10 real invoices (mix of sales and purchase, Estonian and English). An invoice passes if the AI correctly extracts invoice number, date, vendor/customer name, total amount, and at least 80% of line items without correction. Target: 7 out of 10 invoices pass. If fewer than 5 pass, reconsider the AI model or prompt approach before proceeding.

### Risk Mitigation Strategy

| Risk Category | Key Risk | Mitigation |
|---|---|---|
| Technical | Merit auth fails silently (400 with no body) | Use `GET /gettaxes` as first integration test — validates auth before building invoice logic |
| Technical | AI prompt needs iteration to handle real invoices | Treat prompt tuning as explicit dev task with real PDFs before building the review form |
| Technical | Sales/purchase schema confusion | Build sales invoice end-to-end first. Add purchase only after sales is fully working. |
| Technical | Dynamic line item table complexity in vanilla JS | Build static form first (fixed rows), add dynamic add/remove as a second pass |
| Technical | PDF rendering fails for some files | Best-effort rendering — accountant opens PDF separately if viewer fails. Not a workflow blocker. |
| Resource | Motivation loss from invisible progress | Build static frontend first — see the product before wiring the backend |
| Resource | Big-bang integration failure | Vertical slices — each testable end-to-end, never build all layers before testing |
| Resource | Scope creep during development | Explicit MVP boundary — Growth/Vision features are not "easy additions" |
| Technical | Late discovery of real-data issues | Get 3 real invoice PDFs on day one, test every component against them |

For technical and domain-specific risks (AI extraction quality, Merit API errors, VAT handling), see Domain-Specific Requirements.

### Development Guidance

*The following subsections are implementation guidance for the developer, not product requirements. They may be extracted to a separate development guide during architecture planning.*

**Development Approach:** Build in vertical slices, not horizontal layers. Each slice delivers a testable end-to-end capability. Start with visible progress (static frontend), then wire backend components incrementally. Test every slice against real invoice PDFs — never defer real-data testing to the end.

**Get 3 real invoice PDFs on day one.** Use them throughout development. Every component should be tested against real data as it's built.

**Suggested Build Order:**

| Order | Component | Why This Order |
|---|---|---|
| 1st | Static frontend (HTML/Tailwind) | Visible progress — see the product before wiring the backend |
| 2nd | Merit auth + gettaxes | Validate auth with a read-only endpoint before building invoice logic |
| 3rd | AI extraction + prompt tuning | Iterate on prompt with real PDFs before building the form logic |
| 4th | Sales invoice submission (end-to-end) | One schema fully working before adding the second |
| 5th | Frontend form wiring (static rows first) | Connect extraction → form → submission for sales |
| 6th | Purchase invoice submission | Reuse sales code, adapt for purchase differences |
| 7th | Dynamic line items (add/remove rows) | Add complexity to the form after the basic flow works |
| 8th | PDF viewer | Best-effort rendering — not a workflow blocker |
| 9th | Error handling + logging polish | Structured diagnostics across all components |

## Functional Requirements

### PDF Upload & Input

- FR1: Accountant can upload a PDF invoice by dragging it onto the browser window
- FR2: Accountant can upload a PDF invoice by clicking a file picker and selecting a file
- FR3: System rejects files that are not PDFs with a clear error message
- FR4: System rejects PDF files larger than 10 MB with a clear error message
- FR5: System begins processing automatically after a valid PDF is provided — no additional button click required

### AI Extraction

- FR6: System extracts invoice fields from the uploaded PDF using an AI service
- FR7: System detects whether the invoice is a sales invoice or purchase invoice
- FR8: System extracts all available fields: invoice number, dates, vendor/customer details (name, registration number, VAT number, country, address), line items (description, quantity, price, VAT rate), totals, and currency. The complete field list for sales and purchase invoices is defined in the data specification. FR8 establishes the extraction scope — individual field coverage is validated during acceptance testing against real invoices.
- FR9: System leaves fields blank when they cannot be read from the PDF
- FR10: System presents an empty form for manual entry when AI extraction fails entirely
- FR11: System displays a loading indicator during extraction
- FR12: System supports updating the AI extraction prompt without modifying or rebuilding source code
- FR13: System treats AI extraction as failed if the result is missing both an invoice number and all line items — the empty form is shown for manual entry. Partial extraction (some fields present, others missing) is treated as a valid extraction — missing fields are left blank for manual entry.

### PDF Verification

- FR14: Accountant can view the original PDF alongside the extracted data in a split-screen layout with equal panel widths. Panels are fixed — not resizable by the user.
- FR15: System renders the uploaded PDF in a scrollable viewer panel for multi-page invoices
- FR16: System remains fully functional if the PDF cannot be rendered in the browser — the accountant can open the original file separately

### Invoice Form

- FR17: Accountant can see which invoice type was detected (sales or purchase)
- FR18: Accountant can edit any extracted field before submission
- FR19: Accountant can see which fields are required by Merit Aktiva
- FR20: Accountant can add new line items to the invoice
- FR21: Accountant can remove line items from the invoice
- FR22: Accountant can edit any field within a line item
- FR23: System displays VAT rates as human-readable percentages (e.g., "20%"), not as internal identifiers
- FR24: System recalculates subtotal (excl. VAT), VAT amounts (grouped by rate), and total when line item values are changed
- FR25: Accountant can view and edit the invoice currency code
- FR26: System displays the appropriate field set based on invoice type — Customer fields for sales invoices, Vendor fields for purchase invoices
- FR27: Accountant can override the detected invoice type via a toggle or selector at the top of the form. Changing the type triggers the field adaptation described in FR26 and the field clearing described in FR29.
- FR28: System does not persist form state across browser refresh or navigation — all in-progress data is lost. No unsaved-changes warning is displayed.
- FR29: When the accountant switches invoice type, the system clears type-specific fields (vendor/customer identity block and type-only fields such as ExpenseClaim and BankAccount) immediately without warning and retains shared fields (dates, invoice/bill number, currency, line items, amounts). The type switch is the accountant's deliberate action — no confirmation needed.
- FR30: System displays dates in a consistent, human-readable format in the form. The accountant can edit dates using a standard date input.
- FR31: System displays a clear upload prompt (drop zone) as the default state when no invoice is being processed — the initial state is self-explanatory without instructions

### Invoice Submission

- FR32: Accountant can submit a reviewed sales invoice to Merit Aktiva with a single click
- FR33: Accountant can submit a reviewed purchase invoice to Merit Aktiva with a single click
- FR34: System prevents submission when required fields are empty
- FR35: System supports automatic creation of new vendors/customers in Merit when they don't already exist
- FR36: System displays the Merit invoice/bill ID on success, then clears the form and returns to the upload state after a brief display period
- FR37: Submission requires a single click — no confirmation dialog. The review form is the confirmation step.

### Error Handling & Feedback

- FR38: System displays human-readable error messages when Merit rejects an invoice — not raw API codes, HTTP status codes, or stack traces
- FR39: System preserves all form data when a submission fails — the accountant never re-enters data due to a system error
- FR40: System displays a clear error when a file upload fails (wrong type, too large)
- FR41: System displays a clear message when AI extraction fails, with the option to fill the form manually
- FR42: System handles Merit's inconsistent error response patterns (200 with stacktrace, 400 with/without body, 401, 429) and translates each into a human-readable message

### Tax Rate Resolution

- FR43: System fetches the complete list of tax rates from Merit at application startup
- FR44: System maps human-readable VAT percentages to Merit tax ID GUIDs automatically
- FR45: System presents all tax rates available in Merit — not a hardcoded subset
- FR46: System warns on startup if known tax rates cannot be resolved from Merit
- FR47: Accountant can manually select a VAT rate from a dropdown listing all rates available in Merit for any line item if the AI-extracted rate is unrecognized
- FR48: When multiple Merit tax rates share the same percentage, the system presents all matching rates for the accountant to select the correct one

### Operational Diagnostics

- FR49: Maintainer can identify which subsystem caused a failure (AI service, Merit API, or application) and the specific error by reviewing application logs
- FR50: Maintainer can review the tax rate mappings resolved at startup in the application logs
- FR51: System exposes a liveness endpoint confirming the application process is running
- FR52: System exposes a readiness endpoint confirming the tax rate cache is populated

## Non-Functional Requirements

*This section consolidates quality requirements previously introduced in Domain Requirements, Web App Requirements, and Scoping. Those sections provide context; this section provides the testable specification.*

### Performance

| ID | Metric | Target |
|---|---|---|
| NFR1 | AI extraction + form display time | Under 15 seconds for a 2-page PDF |
| NFR2 | Full workflow (upload → review → submit) | Under 1 minute for a clean invoice |
| NFR3 | Merit submission response time | Under 5 seconds |
| NFR4 | Initial page load | Under 2 seconds |

### Security

| ID | Requirement |
|---|---|
| NFR5 | API credentials (Merit and AI service) must never appear in logs, error messages, browser responses, or source code |
| NFR6 | Invoice PDFs are processed in memory only — never written to disk, never forwarded beyond the AI extraction service |
| NFR7 | The application must not be exposed to the public internet without authentication. Trusted private network or VPN is a prerequisite for v1 |
| NFR8 | The API must reject requests from unauthorized origins in production |
| NFR9 | All communication with external APIs must use HTTPS |

### Scalability

| ID | Requirement |
|---|---|
| NFR10 | Backend must be stateless per-request with no global mutable state — supports concurrent request handling |
| NFR11 | Tax rate cache is read-only after startup — safe for concurrent access without locking |
| NFR12 | No architectural assumptions limit the system to a single user or single concurrent request |
| NFR13 | v1 targets a single user processing ~30 invoices/month. Backend architecture must support scaling to multiple concurrent users without refactoring |

### Accessibility

| ID | Requirement |
|---|---|
| NFR14 | WCAG Level A compliance — minimum standard for all interactive elements |
| NFR15 | Color contrast minimum 4.5:1 for body text, 3:1 for large text |
| NFR16 | Full keyboard navigation — the complete workflow must be completable without a mouse |
| NFR17 | Semantic HTML elements for all interactive components — no `<div>` buttons |
| NFR18 | ARIA attributes on dynamic content (`aria-live` on status banner, `aria-busy` during loading) |

### Integration

| ID | Requirement |
|---|---|
| NFR19 | AI extraction module must be provider-agnostic — replaceable without changes to other modules |
| NFR20 | Merit API client must be a self-contained module — no coupling to web framework or frontend |
| NFR21 | External API failures must not crash the application — all external calls must have timeout and error handling |
| NFR22 | Merit API rate limit (100 requests/minute) must be respected — log `X-RateLimit-Remaining` header for observability |
| NFR23 | System must detect and communicate external service failures (AI, Merit) within 30 seconds — no hanging requests or indefinite spinners |

### Maintainability

| ID | Requirement |
|---|---|
| NFR24 | The application must be deployable as a single executable with configuration via environment variables |
| NFR25 | The codebase must build with `cargo build` on stable Rust with no additional system dependencies beyond those listed in the README |
| NFR26 | Clean module boundaries — AI extraction, Merit API client, web handlers, and configuration as separate modules |
| NFR27 | Extraction prompt externalized from source code — updatable without rebuild |
| NFR28 | README must include: build instructions, environment variable reference, deployment steps, and architecture overview |
