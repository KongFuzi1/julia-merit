---
workflowType: 'prd'
workflow: 'edit'
classification:
  domain: 'business-tools'
  projectType: 'web_app'
  complexity: 'low'
inputDocuments:
  - technical_spec.md
  - Merit_api.md
lastEdited: '2026-03-29'
editHistory:
  - date: '2026-03-29'
    changes: 'Added Success Criteria section, fixed 3 vague requirements, added UX form layout note, renumbered sections'
---

# Merit Aktiva Invoice Importer — Business Specification

**Version:** 1.1 | **Date:** March 2026 | **Audience:** Stakeholders, product owner, accountant

---

## 1. Executive Summary

The Merit Aktiva Invoice Importer is a lightweight internal web application that eliminates the manual data entry of invoices into Merit Aktiva accounting software. The user uploads an invoice PDF; the application uses AI to read it, presents the extracted data for review, and submits it to Merit Aktiva automatically. The entire process takes under one minute per invoice, compared to five to ten minutes of manual entry today.

The application targets a single user (the company accountant) processing approximately 30 invoices per month — a mix of sales and purchase invoices. The total operational cost is under €1 per month.

---

## 2. Success Criteria

| ID | Criterion | Metric | Target |
|---|---|---|---|
| SC-01 | Invoice entry time reduction | Time from PDF upload to successful Merit submission | Under 1 minute per invoice (down from 5–10 minutes manual entry) |
| SC-02 | Data entry error elimination | Number of mistyped figures, incorrect VAT rates, or inconsistent vendor names per month | Zero — AI extraction + mandatory human review catches all errors before submission |
| SC-03 | Operational cost | Total monthly API fees (Anthropic + Merit) | Under €2/month at 30 invoices/month |
| SC-04 | Full adoption | Percentage of invoices processed through the application vs. manual Merit entry | 100% of invoices within the first month of deployment |

---

## 3. Problem Statement

### 3.1 Current Situation

Invoices arrive as PDF attachments by email. The accountant opens each PDF, reads the relevant fields, and manually types them into Merit Aktiva through the web interface. This process is:

- **Time-consuming:** 5–10 minutes per invoice, totalling 2–5 hours per month.
- **Error-prone:** figures are mistyped, VAT rates are applied incorrectly, or vendor names are entered inconsistently.
- **Repetitive:** the same vendors and customers appear month after month, but their details are re-entered each time.

### 3.2 Desired Outcome

The accountant receives an invoice PDF, uploads it to the application in the browser, verifies the pre-filled form in under 30 seconds, and clicks Confirm. Merit Aktiva is updated automatically. The accountant never has to open Merit Aktiva's invoice entry form.

---

## 4. Scope

### 4.1 In Scope (v1)

- Upload a single PDF invoice (sales or purchase) via a browser.
- Automatic detection of invoice type (sales vs. purchase) by the AI.
- Pre-filled review form showing all extracted fields — editable before submission.
- Submission to Merit Aktiva via the official REST API.
- Display of the Merit Aktiva invoice ID on successful submission.
- Basic error messages if extraction or submission fails.

### 4.2 Out of Scope (v1)

- Batch upload of multiple PDFs.
- User login / authentication (the app runs on a private network).
- Email integration (automatic ingestion of invoice attachments).
- Mobile app.
- Support for invoices in languages other than those Claude can read (in practice: Estonian, English, any Latin-script language).
- Integration with Merit Palk (payroll module).

---

## 5. User Stories

| ID | As a... | I want to... | So that... |
|---|---|---|---|
| US-01 | Accountant | Upload an invoice PDF | I don't have to type invoice data manually |
| US-02 | Accountant | See all extracted fields in a form before submitting | I can catch and fix any AI reading errors |
| US-03 | Accountant | Have the invoice type detected automatically | I don't have to select sales vs. purchase manually |
| US-04 | Accountant | Submit the invoice to Merit Aktiva with one click | Merit Aktiva is always up to date |
| US-05 | Accountant | See the Merit Aktiva invoice ID after submission | I can confirm it was recorded correctly |
| US-06 | Accountant | Get a clear error message if something goes wrong | I know what to do next |

---

## 6. Functional Requirements

### 6.1 PDF Upload

1. The application must accept PDF files up to 10 MB via a file picker or drag-and-drop in the browser.
2. After the user selects a file, the upload and extraction must start automatically without an additional button click.
3. A loading indicator must be shown during extraction (typical duration: 3–8 seconds).

### 6.2 Invoice Extraction

1. The system must detect whether the invoice is a sales invoice or a purchase invoice and display the correct form layout accordingly.
2. The following fields must be extracted where present in the PDF:
   - Invoice number
   - Invoice date and due date
   - Seller / buyer name, registration number, VAT number, address, country
   - Line items: description, quantity, unit price, VAT rate
   - Subtotal (excl. VAT), VAT amount(s), total amount
   - Currency
3. Fields that cannot be read from the PDF must be left blank in the form for manual entry.

### 6.3 Review Form

1. All extracted fields must be displayed in an editable form before submission.
2. The form must clearly indicate which fields are required by Merit Aktiva.
3. The user must be able to add, edit, or remove invoice line items.
4. The Confirm button must be disabled until all required fields are filled.

The review form displays on a single page with invoice header fields at the top and line items in an editable table below. The invoice type (sales/purchase) must be immediately visible. The original PDF is not displayed — the form is the sole review interface.

### 6.4 Submission to Merit Aktiva

1. On confirmation, the invoice must be submitted to the appropriate Merit Aktiva endpoint (`sendinvoice` or `sendpurchinvoice`).
2. If the vendor or customer does not yet exist in Merit Aktiva, Merit will create them automatically — the application must support this flow.
3. On success, the returned Merit Aktiva invoice ID must be displayed prominently.
4. On failure, the error message from Merit Aktiva must be shown as a human-readable sentence — not a raw HTTP status code, API error code, or stack trace.

---

## 7. Non-Functional Requirements

| Category | Requirement |
|---|---|
| Performance | Extraction and form display must complete within 15 seconds for a 2-page PDF. |
| Availability | The application must be accessible during working hours (09:00–18:00 EET). Downtime outside these hours is acceptable. |
| Cost | Total operational cost (API fees) must not exceed €2/month at 30 invoices/month. |
| Usability | A user with no prior exposure to the application completes the upload-review-submit workflow in under 3 minutes on first attempt, guided only by the UI. |
| Security | API credentials must never be exposed in the browser or in logs. The PDF is never stored on disk — processed in memory only. |
| Maintainability | The codebase must compile and run on any machine with Rust stable installed, using only a `.env` file for configuration. |

---

## 8. Cost Model

The only recurring operational cost is the Anthropic API fee for PDF extraction.

| Item | Quantity | Unit cost | Monthly total |
|---|---|---|---|
| PDF parsed by Claude Haiku 3.5 | 30 invoices | ~€0.005 | ~€0.15 |
| Merit Aktiva API | 30 calls | Included in Merit subscription | €0.00 |
| Hosting (runs locally or on existing server) | — | €0.00 | €0.00 |
| **Total** | | | **~€0.15 / month** |

*Estimate based on Anthropic Haiku 3.5 pricing of $0.80 per million input tokens and $4.00 per million output tokens, with approximately 1,600 input tokens and 200 output tokens per invoice.*

---

## 9. End-to-End Workflow

| Step | Actor | Action | System response |
|---|---|---|---|
| 1 | Accountant | Opens the web application in the browser | Upload screen is displayed |
| 2 | Accountant | Selects or drags an invoice PDF | File is uploaded; loading spinner appears |
| 3 | System | Sends PDF to Claude Haiku for extraction | AI reads all visible invoice fields |
| 4 | System | Returns extracted data to browser | Review form appears, pre-filled with all detected fields |
| 5 | Accountant | Reviews and corrects any field values | Form updates in real time |
| 6 | Accountant | Clicks Confirm & Submit | Invoice is submitted to Merit Aktiva |
| 7 | System | Receives success response from Merit | Invoice ID is displayed; form is cleared |
| 8 | Accountant | Notes the invoice ID | Workflow complete |

---

## 10. Acceptance Criteria

The application is considered ready for production use when all of the following are true:

1. A real sales invoice PDF can be uploaded and submitted to Merit Aktiva successfully, appearing correctly in the Merit Aktiva invoice list.
2. A real purchase invoice PDF can be uploaded and submitted to Merit Aktiva successfully.
3. If a required field is missing from the PDF, the form highlights the empty field and prevents submission until it is filled.
4. If Merit Aktiva returns an error, a readable error message is shown — not a raw API error code.
5. The total time from PDF upload to successful submission is under 60 seconds for a standard 2-page invoice.
6. The application works correctly in the latest version of Chrome, Firefox, and Safari.

---

## 11. Risks & Mitigations

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Claude misreads a field (e.g. wrong amount) | Medium | High | Review step is mandatory; user verifies before submission |
| TaxId GUID for the Estonian VAT rate changes | Low | High | Fetch tax list at startup; alert if known GUIDs are not found |
| Anthropic API is unavailable | Low | Medium | Show clear error; user can fill form manually and submit |
| Merit Aktiva API changes | Low | High | Monitor Merit changelog; pin API to v1 endpoint |
| API key is accidentally exposed | Low | High | Rotate key immediately; never log or display credentials |

---

## 12. External References

- Merit Aktiva API overview: https://api.merit.ee/merit-aktiva-api/
- Merit Aktiva API reference manual: https://api.merit.ee/connecting-robots/reference-manual/
- Merit Aktiva authentication: https://api.merit.ee/connecting-robots/reference-manual/authentication/
- Create sales invoice: https://api.merit.ee/connecting-robots/reference-manual/sales-invoices/create-sales-invoice/
- Create purchase invoice: https://api.merit.ee/connecting-robots/reference-manual/purchase-invoices/create-purchase-invoice/
- Anthropic Claude API (Messages): https://docs.anthropic.com/en/api/messages
- Anthropic model pricing: https://www.anthropic.com/pricing
