# Merit Aktiva Invoice Importer — Technical Specification

**Version:** 1.1 | **Date:** March 2026 | **Status:** Draft

---

## 1. Overview

This document specifies the technical architecture, data flows, API integrations, and implementation details for the Merit Aktiva Invoice Importer — a two-tier web application that parses invoice PDFs using the Anthropic Claude API (Haiku model) and submits structured invoice data to Merit Aktiva via its REST API.

**Primary goal:** allow a non-technical user to upload an invoice PDF, review the extracted data in a browser form, and submit it directly into Merit Aktiva with a single click.

---

## 2. System Architecture

### 2.1 Components

| Component | Technology | Responsibility |
|---|---|---|
| Frontend | HTML5 / Vanilla JS | PDF upload, review form, confirm & submit |
| Backend | Rust (Axum 0.7) | Orchestration, Anthropic API calls, Merit API calls |
| PDF Parser | Anthropic Claude Haiku 3.5 | Extract structured invoice fields from PDF bytes |
| Invoice Store | Merit Aktiva REST API v1 | Persist sales and purchase invoices |

### 2.2 Data Flow

1. User selects a PDF in the browser and clicks Upload.
2. Browser POSTs the raw PDF bytes to `POST /api/parse` (multipart/form-data).
3. Rust backend base64-encodes the PDF and sends it to the Anthropic Messages API with the extraction prompt.
4. Claude Haiku returns a JSON object containing all detected invoice fields.
5. Backend validates the JSON against the `SalesInvoice` or `PurchaseInvoice` schema and returns it to the browser.
6. Browser renders a pre-filled review form. The user corrects any errors and clicks Confirm.
7. Browser POSTs the confirmed invoice to `POST /api/submit/{type}` (type = `sales` | `purchase`).
8. Rust backend signs the request with HMAC-SHA256 and calls the appropriate Merit Aktiva endpoint.
9. On success, Merit returns `InvoiceId` / `BillId` which is displayed to the user.

### 2.3 Deployment

Single binary deployment. The Rust binary serves both the static frontend assets and the API routes. No separate web server is required. Configuration is via environment variables in a `.env` file.

---

## 3. External API References

### 3.1 Merit Aktiva REST API

Full reference manual: https://api.merit.ee/connecting-robots/reference-manual/

#### Authentication

Reference: https://api.merit.ee/connecting-robots/reference-manual/authentication/

All requests require three query string parameters: `apiId`, `timestamp`, and `signature`. The signature is computed as:

```
dataToSign     = utf8_to_bytes(apiId + timestamp + httpBody)
hmacKey        = ascii_to_bytes(apiKey)          // NOT base64-decoded!
signatureBytes = hmac_sha256(hmacKey, dataToSign)
signature      = base64(signatureBytes)
```

**Important:** The API key is used as raw ASCII bytes, not base64-decoded. Even though the key looks like a base64 string (e.g. `EXAMPLE_BASE64_LOOKING_KEY_xxxxxxxxxxxxxxxx=`), it must be converted to bytes via ASCII encoding.

The timestamp must be in UTC, formatted as `yyyyMMddHHmmss`. Requests with stale or future timestamps are rejected. The signature must be URL-encoded when appended to the query string.

Example signed URL format:
```
POST /api/v1/sendinvoice?apiId=<apiId>&timestamp=<yyyyMMddHHmmss>&signature=<url-encoded-base64-signature>
```

#### Sales Invoice Endpoint

Reference: https://api.merit.ee/connecting-robots/reference-manual/sales-invoices/create-sales-invoice/

**Endpoint (Estonia):** `POST https://aktiva.merit.ee/api/v1/sendinvoice`

**Success response fields:** `CustomerId`, `InvoiceId`, `InvoiceNo`, `RefNo`, `NewCustomer`

**Customer resolution:** Merit supports 3 use cases:
1. **New customer** — if `Customer.Name` is not found, Merit creates a new customer record.
2. **Existing by name** — if the name exists, Merit takes info from the existing record (ignores other fields in payload).
3. **Existing by ID** — pass `Customer.Id` (GUID) to match exactly, bypassing name lookup.

**Credit invoices:** Use the same endpoint with negative `Quantity` (and negative `DiscountAmount` if applicable). No separate endpoint needed.

##### SalesInvoice payload

| Field | Type | Required | Notes |
|---|---|---|---|
| Customer | CustomerObject | Yes | See below |
| DocDate | Date | Yes | |
| DueDate | Date | No | |
| TransactionDate | Date | No | |
| InvoiceNo | Str 35 | Yes | |
| RefNo | Str 36 | No | Auto-generated if not specified |
| CurrencyCode | Str 4 | No | e.g. `EUR` |
| InvoiceRow | Array | Yes | See InvoiceRowObject below |
| TaxAmount | Array | Yes | Grouped & summed by TaxId |
| TotalAmount | Decimal 18.2 | Yes | Amount excl. VAT |
| RoundingAmount | Decimal 18.2 | No | For rounding total; does not affect TotalAmount |
| Hcomment | String 4K | No | Comment before invoice rows |
| Fcomment | String 4K | No | Comment after invoice rows |

##### CustomerObject

| Field | Type | Required | Notes |
|---|---|---|---|
| Id | GUID | No | If filled and found, other fields ignored |
| Name | Str 150 | Yes (new) | Required when adding new customer |
| RegNo | Str 30 | No | |
| NotTDCustomer | Bool | Yes (new) | `true` for physical persons / foreign companies |
| VatRegNo | Str 30 | No | |
| CountryCode | Str 2 | Yes (new) | ISO 3166-1 alpha-2 |
| Address | Str 100 | No | |
| City | Str 30 | No | |
| County | Str 100 | No | |
| PostalCode | Str 15 | No | |
| PhoneNo | Str 50 | No | |
| Email | Str 80 | No | |

##### InvoiceRowObject (Sales)

| Field | Type | Required | Notes |
|---|---|---|---|
| Item.Code | Str 20 | Yes | Must exist in DB, or set Type to auto-create |
| Item.Description | Str 150 | Yes | Truncated at 150 chars |
| Item.Type | Int | Yes (new) | 1 = stock, 2 = service, 3 = item. Required when item is new |
| Quantity | Decimal 18.3 | Yes | Negative for credit invoices |
| Price | Decimal 18.7 | Yes | |
| DiscountPct | Decimal 18.2 | No | |
| DiscountAmount | Decimal 18.2 | No | |
| TaxId | GUID | Yes | Fetch from `GET /gettaxes` |

##### TaxObject

| Field | Type | Required | Notes |
|---|---|---|---|
| TaxId | GUID | Yes | Must match a TaxId from `GET /gettaxes` |
| Amount | Decimal 18.2 | Yes | Sum of VAT amounts for this rate across all rows |

#### Purchase Invoice Endpoint

Reference: https://api.merit.ee/connecting-robots/reference-manual/purchase-invoices/create-purchase-invoice/

**Endpoint (Estonia):** `POST https://aktiva.merit.ee/api/v1/sendpurchinvoice`

**Success response fields:** `VendorId`, `BillId`, `BillNo`, `RefNo`, `BatcInfo`

**Note:** This endpoint creates the document and general ledger records without any confirmation. For approval-based workflows, use `sendpurchorder` instead (out of scope for v1).

**Vendor resolution:** Same pattern as customers — Merit finds by `Id` (GUID) or `Name`, or creates a new vendor if not found.

##### PurchaseInvoice payload

| Field | Type | Required | Notes |
|---|---|---|---|
| Vendor | VendorObject | Yes | See below |
| ExpenseClaim | Bool | Yes | `false` for normal purchase invoices |
| DocDate | Date | Yes | |
| DueDate | Date | No | |
| TransactionDate | Date | No | |
| BillNo | Str 35 | No | Supplier's invoice number |
| RefNo | Str 36 | No | |
| BankAccount | Str 50 | No | |
| CurrencyCode | Str 4 | No | e.g. `EUR` |
| InvoiceRow | Array | Yes | See InvoiceRowObject below |
| TaxAmount | Array | Yes | Required, grouped & summed by TaxId |
| TotalAmount | Decimal 18.2 | Yes | Amount excl. VAT |
| RoundingAmount | Decimal 18.2 | No | For rounding total; does not affect TotalAmount |
| Hcomment | String 4K | No | Comment before invoice rows |
| Fcomment | String 4K | No | Comment after invoice rows |

##### VendorObject

| Field | Type | Required | Notes |
|---|---|---|---|
| Id | GUID | No | If filled and found, other fields ignored |
| Name | Str 150 | Yes (new) | Required when adding new vendor |
| RegNo | Str 30 | No | |
| VatAccountable | Bool | Yes (new) | `true` or `false` (lowercase) |
| VatRegNo | Str 30 | No | |
| CountryCode | Str 2 | Yes (new) | ISO 3166-1 alpha-2 |
| Address | Str 100 | No | |
| City | Str 30 | No | |
| County | Str 100 | No | |
| PostalCode | Str 15 | No | |
| PhoneNo | Str 50 | No | |
| Email | Str 80 | No | |

##### InvoiceRowObject (Purchase)

| Field | Type | Required | Notes |
|---|---|---|---|
| Item.Code | Str 20 | Yes | Must exist in DB, or set Type to auto-create |
| Item.Description | Str 100 | Yes | |
| Item.Type | Int | Yes (new) | 1 = stock, 2 = service, 3 = item. Required when item is new |
| Quantity | Decimal 18.3 | No | |
| Price | Decimal 18.7 | No | |
| TaxId | GUID | Yes | Fetch from `GET /gettaxes` |
| GLAccountCode | Str 10 | No | General ledger account; must exist in DB if used |

##### TaxObject

| Field | Type | Required | Notes |
|---|---|---|---|
| TaxId | GUID | Yes | Must match a TaxId from `GET /gettaxes` |
| Amount | Decimal 18.2 | Yes | Sum of VAT amounts for this rate |

#### Tax Rates Endpoint

Before submitting any invoice, the backend must resolve the `TaxId` GUID for each VAT rate in use. This is fetched once at startup and cached in memory.

**Endpoint:** `GET https://aktiva.merit.ee/api/v1/gettaxes`

**Payload:** `{}` (empty object, no parameters needed)

**Response:** Array of tax objects:

| Field | Type | Notes |
|---|---|---|
| Id | GUID | The `TaxId` used in invoice rows and TaxAmount arrays |
| Code | Str 16 | Short code |
| Name | Str 40 | Estonian name (e.g. "20% käibemaks") |
| NameEN | Str 40 | English name |
| NameRU | Str 40 | Russian name |
| TaxPct | Decimal 2.2 | Tax percentage (e.g. `20.00`) |

The backend maps `TaxPct` → `Id` and caches it at startup. When the AI extracts "VAT 20%" from a PDF, the backend resolves it to the matching GUID.

#### Representation Format Rules

These rules apply to **all** Merit API request payloads:

- All JSON must be UTF-8 encoded.
- Date and time values use the format `yyyyMMddHHmmss` (e.g. `20200506000000`).
- Dot (`.`) is the decimal separator.
- Booleans are `"true"` or `"false"` (lowercase strings, not `1`/`0`).
- Empty values use lowercase `null`.
- Percentage fields are whole values (e.g. `5` for 5%, not `0.05`).

#### API Constraints

- **No invoice update** — you cannot update an existing invoice. To correct one, delete it and create a new one.
- **Max 500 rows** per document (invoice, offer, GL transaction).
- **Rate limit:** 100 requests per minute. Exceeding returns HTTP 429 with `Retry-After` header.
- **Response format:** Success returns HTTP 200 with a JSON object. Dates in responses use `YYYY-mm-DDTHH:mm:ss` format.

#### Error Responses

| Status | Meaning |
|---|---|
| 200 + stacktrace | Payload makes no sense (e.g. invoice without rows) |
| 400 Bad Request (no body) | API ID is wrong |
| 400 Bad Request (with body) | Payload error — body contains description |
| 401 Unauthorized `api-wronglicense` | Company creator lacks PRO/PREMIUM license |
| 429 Too Many Requests | Rate limit exceeded |

#### Attachment Support (Purchase Invoices)

Purchase invoices support an `Attachment` field to attach the original PDF:

| Field | Type | Notes |
|---|---|---|
| Attachment.FileName | Str | Original filename |
| Attachment.FileContent | Str | PDF in Base64 format |

> **Note:** Merit validates attachments. Broken or incorrectly encoded Base64 files will cause errors. This is optional for v1 but could be added to preserve the source PDF in Merit.

---

### 3.2 Anthropic Claude API

API reference: https://docs.anthropic.com/en/api/messages

- **Model:** `claude-haiku-4-5-20251001`
- **Endpoint:** `POST https://api.anthropic.com/v1/messages`
- **Estimated cost:** ~€0.15–0.20/month at 30 invoices/month (Haiku pricing: $0.80/$4.00 per MTok input/output)

The PDF is sent as a base64-encoded document block in the user message. The system prompt instructs the model to return only a JSON object with no preamble. The backend strips any accidental markdown fences before parsing.

#### Extraction Prompt

System prompt sent with every parse request:

```
You are an invoice data extractor. Extract all invoice fields from the attached PDF
and return ONLY a valid JSON object — no preamble, no explanation, no markdown fences.
Detect whether this is a sales invoice (you are the seller) or a purchase invoice
(you are the buyer) and set "invoice_type" to "sales" or "purchase".
Return null for any field you cannot find.
```

---

## 4. Internal REST API (Rust/Axum)

| Method | Path | Description |
|---|---|---|
| POST | /api/parse | Accept PDF, return extracted invoice JSON |
| POST | /api/submit/sales | Submit confirmed sales invoice to Merit |
| POST | /api/submit/purchase | Submit confirmed purchase invoice to Merit |
| GET | /api/health | Liveness check |
| GET | /* | Serve static frontend assets |

### 4.1 POST /api/parse

- **Content-Type:** `multipart/form-data` | Field name: `file`
- **Response 200:** `{ "invoice_type": "sales"|"purchase", "data": { ...extracted fields... } }`
- **Response 400:** `{ "error": "..." }`

### 4.2 POST /api/submit/{type}

- **Content-Type:** `application/json` | Body: full invoice object matching Merit schema
- **Response 200:** `{ "success": true, "data": { "InvoiceId": "...", ... } }`
- **Response 422:** `{ "success": false, "error": "Merit API error 422: ..." }`

---

## 5. Rust Project Structure

| File | Contents |
|---|---|
| `src/main.rs` | Axum router setup, state initialisation, static file serving |
| `src/config.rs` | `AppConfig` struct, `.env` loading via `dotenvy` |
| `src/merit_auth.rs` | HMAC-SHA256 signature, timestamp, URL builder |
| `src/merit_client.rs` | `post_to_merit()`, `get_taxes()`, tax cache |
| `src/merit_types.rs` | `SalesInvoice`, `PurchaseInvoice`, `CustomerObject`, `VendorObject`, etc. |
| `src/claude_parser.rs` | PDF bytes → Anthropic API call → parsed invoice JSON |
| `src/handlers.rs` | Axum handler functions for `/api/parse` and `/api/submit/*` |
| `src/errors.rs` | `AppError` enum implementing `IntoResponse` |
| `frontend/index.html` | Single-page UI (upload + review form + tabs) |

### 5.1 Key Dependencies (Cargo.toml)

| Crate | Version | Purpose |
|---|---|---|
| axum | 0.7 | HTTP server and routing |
| tokio | 1 (full) | Async runtime |
| reqwest | 0.12 (json) | HTTP client for external APIs |
| serde / serde_json | 1 | JSON serialisation |
| hmac + sha2 | 0.12 / 0.10 | HMAC-SHA256 signing |
| base64 | 0.22 | Key decoding and PDF encoding |
| chrono | 0.4 | UTC timestamp formatting |
| urlencoding | 2 | Signature URL encoding |
| dotenvy | 0.15 | Environment variable loading |
| tower-http | 0.5 | CORS, static file serving |
| anyhow | 1 | Error handling |

---

## 6. Environment Variables (.env)

| Variable | Example value | Description |
|---|---|---|
| MERIT_API_ID | `cef55375-...` | Merit Aktiva API ID |
| MERIT_API_KEY | `z6Yez/S+...` | Merit Aktiva API Key (used as ASCII bytes for HMAC, not base64-decoded) |
| ANTHROPIC_API_KEY | `sk-ant-...` | Anthropic API key |
| MERIT_BASE_URL | `https://aktiva.merit.ee/api/v1` | Merit base URL |
| HOST | `0.0.0.0` | Bind address |
| PORT | `3000` | Listen port |

> **Important:** The `.env` file must never be committed to version control. Add it to `.gitignore` immediately.

---

## 7. Security Considerations

- API credentials are loaded from environment variables only — never hardcoded or logged.
- The `MERIT_API_KEY` should be regenerated immediately if it has ever appeared in a chat log, commit, or shared document.
- The backend never forwards raw PDF bytes to the client — only the extracted JSON is returned.
- All Merit API requests are signed with a fresh timestamp on every call. Replay attacks are prevented by Merit's timestamp validation window.
- CORS should be restricted to the known frontend origin in production.
- File upload size should be limited to 10 MB on the Axum extractor.

---

## 8. Error Handling

| Scenario | HTTP status | User-facing message |
|---|---|---|
| PDF too large (>10 MB) | 400 | File too large. Maximum size is 10 MB. |
| Claude returns malformed JSON | 422 | Could not parse invoice. Please fill the form manually. |
| Merit returns 422 (validation) | 422 | Merit rejected the invoice: `<Merit error text>` |
| Merit returns 429 (rate limit) | 429 | Too many requests. Please wait a moment and retry. |
| Network timeout | 504 | Request timed out. Please retry. |
| Missing required field | 400 | Field `<n>` is required. |

---

## 9. Rate Limits

Merit Aktiva rate limit reference: https://api.merit.ee/connecting-robots/reference-manual/rate-limiter/

At 30 invoices per month, rate limiting is not a practical concern. The backend does not implement retry logic in v1 but should log the `X-RateLimit-Remaining` header for observability.

---

## 10. Known Constraints & Future Work

- `TaxId` GUIDs must be pre-fetched from the Merit company database. The mapping (e.g. 20% VAT → GUID) is company-specific and must be configured at startup.
- Claude may misread handwritten or poorly scanned PDFs. The review step is essential for catching extraction errors.
- v1 supports one invoice per PDF. Batch PDFs are out of scope.
- No authentication layer on the web UI in v1 — the app is assumed to run on a private network or behind a VPN.
- Future: add a simple login page, audit log of submitted invoices, and retry queue for failed Merit submissions.
