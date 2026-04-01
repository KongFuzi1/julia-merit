# Merit Aktiva API — Quick Reference for Invoice Importer

**Source:** https://api.merit.ee/connecting-robots/reference-manual/

This file contains only the endpoints relevant to the Invoice Importer project. For the full API, see the link above.

---

## Endpoints Used in v1

| Endpoint | Method | Purpose |
|---|---|---|
| `/api/v1/sendinvoice` | POST | Create sales invoice (also credit invoices with negative qty) |
| `/api/v1/sendpurchinvoice` | POST | Create purchase invoice (straight to bookkeeping) |
| `/api/v1/gettaxes` | GET | Fetch tax rates and their GUIDs |

**Base URL (Estonia):** `https://aktiva.merit.ee`

---

## Authentication

All endpoints require query string parameters: `apiId`, `timestamp`, `signature`.

```
dataToSign     = utf8_to_bytes(apiId + timestamp + httpBody)
hmacKey        = ascii_to_bytes(apiKey)       // NOT base64-decoded
signatureBytes = hmac_sha256(hmacKey, dataToSign)
signature      = base64(signatureBytes)
```

- Timestamp: UTC, format `yyyyMMddHHmmss`
- Signature must be URL-encoded in the query string
- Create fresh timestamps for every request (important for retries)

**Example signed URL:**
```
POST /api/v1/sendinvoice?apiId=670fe52f-...&timestamp=20240624205902&signature=dt6dkfuj%2BOfX01Y...
```

---

## Representation Format Rules

- JSON must be UTF-8 encoded
- Dates: `yyyyMMddHHmmss` (e.g. `20200506000000`)
- Decimal separator: dot (`.`)
- Booleans: `"true"` / `"false"` (lowercase, not 1/0)
- Nulls: lowercase `null`
- Percentages: whole values (5 for 5%, not 0.05)

---

## Rate Limits

- 100 requests per minute
- Exceeding returns HTTP 429 with headers:
  - `Retry-After` (seconds)
  - `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset`
- Max 500 rows per document

---

## Error Responses

| Status | Body | Meaning |
|---|---|---|
| 200 | Stacktrace | Nonsensical payload (e.g. invoice without rows) |
| 400 | (empty) | Wrong API ID |
| 400 | Error description | Payload error |
| 401 | `api-wronglicense` | Company lacks PRO/PREMIUM license |
| 429 | | Rate limit exceeded |

---

## Important Constraints

- **Cannot update invoices** — delete and recreate instead
- **Cannot get next invoice number** — use own numbering, remember last number
- Merit is multi-tenant with 10+ server instances; no write locks

---

## Create Sales Invoice

**Endpoint:** `POST /api/v1/sendinvoice`

**Credit invoices:** Same endpoint, negative `Quantity` and negative `DiscountAmount`.

### Payload

```json
{
  "Customer": { /* CustomerObject */ },
  "DocDate": "20200506000000",
  "DueDate": "20200516000000",
  "TransactionDate": "20200506000000",
  "InvoiceNo": "A00001",
  "RefNo": "99999",
  "CurrencyCode": "EUR",
  "InvoiceRow": [ /* InvoiceRowObjects */ ],
  "TaxAmount": [ /* TaxObjects */ ],
  "TotalAmount": 375.00,
  "RoundingAmount": 0,
  "Hcomment": "",
  "Fcomment": ""
}
```

### CustomerObject

3 use cases:
1. **New customer** — name not found, Merit creates record
2. **Existing by name** — Merit uses existing record, ignores other fields
3. **By ID** — pass `Id` GUID, bypass name lookup

| Field | Type | Required | Notes |
|---|---|---|---|
| Id | GUID | No | If found, other fields ignored |
| Name | Str 150 | Yes (new) | Required when adding |
| RegNo | Str 30 | No | |
| NotTDCustomer | Bool | Yes (new) | EE: `true` for physical persons & foreign companies |
| VatRegNo | Str 30 | No | |
| CurrencyCode | Str 30 | No | |
| PaymentDeadLine | Int | No | Default from settings |
| OverDueCharge | Dec 5.2 | No | Default from settings |
| Address | Str 100 | No | |
| CountryCode | Str 2 | Yes (new) | ISO 3166-1 alpha-2 |
| County | Str 100 | No | |
| City | Str 30 | No | |
| PostalCode | Str 15 | No | |
| PhoneNo | Str 50 | No | |
| Email | Str 80 | No | |

### InvoiceRowObject (Sales)

| Field | Type | Required | Notes |
|---|---|---|---|
| Item.Code | Str 20 | Yes | Must exist in DB or provide Type to auto-create |
| Item.Description | Str 150 | Yes | Truncated at 150 chars |
| Item.Type | Int | Yes (new) | 1=stock, 2=service, 3=item. Required when item is new |
| Item.UOMName | Str 64 | No | Unit name |
| Quantity | Dec 18.3 | Yes | Negative for credit invoices |
| Price | Dec 18.7 | Yes | If missing, searched from sales price table |
| DiscountPct | Dec 18.2 | No | |
| DiscountAmount | Dec 18.2 | No | = Qty * Price * (Pct/100), not rounded |
| TaxId | GUID | Yes | From `gettaxes` endpoint |

**Important:** Items with different VAT rates MUST have different item codes. Goods and services must not be summed up together (for VAT declarations).

### TaxObject

Taxes must be grouped and summed by TaxId across all rows.

| Field | Type | Required |
|---|---|---|
| TaxId | GUID | Yes |
| Amount | Dec 18.2 | Yes |

### Successful Result

```json
{
  "CustomerId": "guid",
  "InvoiceId": "guid",
  "InvoiceNo": "A00001",
  "RefNo": "99999",
  "NewCustomer": null
}
```

---

## Create Purchase Invoice

**Endpoint:** `POST /api/v1/sendpurchinvoice`

Creates document and GL records without approval. For approval workflow, use `sendpurchorder` instead.

### Payload

```json
{
  "Vendor": { /* VendorObject */ },
  "ExpenseClaim": false,
  "DocDate": "20200506",
  "DueDate": "20200506",
  "TransactionDate": "20200506",
  "BillNo": "987654324",
  "RefNo": null,
  "BankAccount": "",
  "CurrencyCode": "EUR",
  "InvoiceRow": [ /* InvoiceRowObjects */ ],
  "TaxAmount": [ /* TaxObjects */ ],
  "TotalAmount": 10.00,
  "Hcomment": null,
  "Fcomment": null,
  "Attachment": { "FileName": "invoice.pdf", "FileContent": "<base64>" }
}
```

### VendorObject

Same pattern as CustomerObject — find by Id, by Name, or auto-create.

| Field | Type | Required | Notes |
|---|---|---|---|
| Id | GUID | No | If found, other fields ignored |
| Name | Str 150 | Yes (new) | Required when adding |
| RegNo | Str 30 | No | |
| VatAccountable | Bool | Yes (new) | `true` or `false` (lowercase) |
| VatRegNo | Str 30 | No | |
| CurrencyCode | Str 4 | No | |
| PaymentDeadLine | Int | No | Default from settings |
| OverDueCharge | Dec 5.2 | No | Default from settings |
| Address | Str 100 | No | |
| CountryCode | Str 2 | Yes (new) | ISO 3166-1 alpha-2 |
| County | Str 100 | No | |
| City | Str 30 | No | |
| PostalCode | Str 15 | No | |
| PhoneNo | Str 50 | No | |
| Email | Str 80 | No | |

### InvoiceRowObject (Purchase)

| Field | Type | Required | Notes |
|---|---|---|---|
| Item.Code | Str 20 | Yes | Must exist in DB or provide Type to auto-create |
| Item.Description | Str 100 | Yes | |
| Item.Type | Int | Yes (new) | 1=stock, 2=service, 3=item |
| Item.UOMName | Str 64 | No | Required for stock items |
| Quantity | Dec 18.3 | No | |
| Price | Dec 18.7 | No | |
| TaxId | GUID | Yes | From `gettaxes` endpoint |
| GLAccountCode | Str 10 | No | Must exist in DB if used |
| CostCenterCode | Str 20 | No | Must exist in DB if used |

### AttachmentObject

| Field | Type | Notes |
|---|---|---|
| FileName | Str | |
| FileContent | Str | PDF in Base64. Must be valid — Merit validates this |

### Successful Result

```json
{
  "VendorId": "guid",
  "BillId": "guid",
  "BillNo": "987654324",
  "RefNo": null,
  "BatcInfo": "..."
}
```

---

## Get Taxes

**Endpoint:** `GET /api/v1/gettaxes`

**Payload:** `{}` (no parameters needed — returns all tax rates in the system)

You can also see the list in Merit GUI: Settings >> VAT settings.

### Response

Array of tax objects:

| Field | Type | Notes |
|---|---|---|
| Id | GUID | The `TaxId` to use in invoice rows and TaxAmount arrays |
| Code | Str 16 | Short code |
| Name | Str 40 | Estonian name |
| NameEN | Str 40 | English name |
| NameRU | Str 40 | Russian name |
| TaxPct | Decimal 2.2 | Tax percentage (e.g. `20.00` for 20%) |

---

## Other Useful Endpoints (Not Used in v1)

| Endpoint | Purpose |
|---|---|
| `GET /api/v1/getinvoices` | List sales invoices by period (max 3 months) |
| `GET /api/v1/getinvoice` | Get sales invoice details by ID |
| `GET /api/v1/getpurchorders` | List purchase invoices by period (max 3 months) |
| `GET /api/v1/getpurchorder` | Get purchase invoice details by ID |
| `POST /api/v1/deleteinvoice` | Delete sales invoice by ID |
| `POST /api/v1/deletepurchinvoice` | Delete purchase invoice by ID |
| `POST /api/v1/sendpurchorder` | Create purchase invoice waiting approval |
| `GET /api/v1/getcustomers` | Get customer list (by name/regNo/vatRegNo) |
| `GET /api/v1/getvendors` | Get vendor list |
| `GET /api/v1/getaccounts` | Get chart of accounts |
| `GET /api/v1/getbanks` | Get bank accounts list |
| `GET /api/v2/getpaymenttypes` | Get payment method list |

**Note on getcustomers/getvendors:** Merit warns that querying the full list may fail on large databases (stacktrace). Use name/regNo filters instead of requesting all records. This is relevant if we ever add fuzzy vendor matching in v2.

---

## PHP Example (Auth Reference)

From the official docs — confirms `hash_hmac` uses the key as-is (ASCII), not base64-decoded:

```php
function signURL($id, $key, $timestamp, $json) {
  $signable = $id.$timestamp.$json;
  $rawSig = hash_hmac('sha256', $signable, $key, true);
  $base64Sig = base64_encode($rawSig);
  return $base64Sig;
}
```
