use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

// --- Tax rates (from GET /gettaxes) ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxEntry {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Code")]
    pub code: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "TaxPct")]
    pub tax_pct: Decimal,
}

// --- Sales Invoice payload ---

#[derive(Debug, Serialize)]
pub struct SalesInvoice {
    #[serde(rename = "Customer")]
    pub customer: CustomerObject,
    #[serde(rename = "DocDate")]
    pub doc_date: String,
    #[serde(rename = "DueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    #[serde(rename = "InvoiceNo")]
    pub invoice_no: String,
    #[serde(rename = "CurrencyCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,
    #[serde(rename = "InvoiceRow")]
    pub invoice_row: Vec<SalesInvoiceRow>,
    #[serde(rename = "TaxAmount")]
    pub tax_amount: Vec<TaxObject>,
    #[serde(rename = "TotalAmount")]
    pub total_amount: Decimal,
    #[serde(rename = "Hcomment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hcomment: Option<String>,
    #[serde(rename = "Fcomment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fcomment: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerObject {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "RegNo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reg_no: Option<String>,
    #[serde(rename = "NotTDCustomer")]
    pub not_td_customer: bool,
    #[serde(rename = "VatRegNo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_reg_no: Option<String>,
    #[serde(rename = "CountryCode")]
    pub country_code: String,
    #[serde(rename = "Address")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SalesInvoiceRow {
    #[serde(rename = "Item")]
    pub item: ItemObject,
    #[serde(rename = "Quantity")]
    pub quantity: Decimal,
    #[serde(rename = "Price")]
    pub price: Decimal,
    #[serde(rename = "TaxId")]
    pub tax_id: String,
}

#[derive(Debug, Serialize)]
pub struct ItemObject {
    #[serde(rename = "Code")]
    pub code: String,
    #[serde(rename = "Description")]
    pub description: String,
    #[serde(rename = "Type")]
    pub item_type: i32,
}

// --- Purchase Invoice payload ---

#[derive(Debug, Serialize)]
pub struct PurchaseInvoice {
    #[serde(rename = "Vendor")]
    pub vendor: VendorObject,
    #[serde(rename = "ExpenseClaim")]
    pub expense_claim: bool,
    #[serde(rename = "DocDate")]
    pub doc_date: String,
    #[serde(rename = "DueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    #[serde(rename = "BillNo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill_no: Option<String>,
    #[serde(rename = "RefNo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ref_no: Option<String>,
    #[serde(rename = "BankAccount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_account: Option<String>,
    #[serde(rename = "CurrencyCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,
    #[serde(rename = "InvoiceRow")]
    pub invoice_row: Vec<PurchaseInvoiceRow>,
    #[serde(rename = "TaxAmount")]
    pub tax_amount: Vec<TaxObject>,
    #[serde(rename = "TotalAmount")]
    pub total_amount: Decimal,
    #[serde(rename = "Hcomment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hcomment: Option<String>,
    #[serde(rename = "Fcomment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fcomment: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct VendorObject {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "RegNo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reg_no: Option<String>,
    #[serde(rename = "VatAccountable")]
    pub vat_accountable: bool,
    #[serde(rename = "VatRegNo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_reg_no: Option<String>,
    #[serde(rename = "CountryCode")]
    pub country_code: String,
    #[serde(rename = "Address")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PurchaseInvoiceRow {
    #[serde(rename = "Item")]
    pub item: ItemObject,
    #[serde(rename = "Quantity")]
    pub quantity: Decimal,
    #[serde(rename = "Price")]
    pub price: Decimal,
    #[serde(rename = "TaxId")]
    pub tax_id: String,
}

// --- Shared types ---

#[derive(Debug, Serialize)]
pub struct TaxObject {
    #[serde(rename = "TaxId")]
    pub tax_id: String,
    #[serde(rename = "Amount")]
    pub amount: Decimal,
}

// --- Response types ---

#[derive(Debug, Deserialize)]
pub struct SalesInvoiceResponse {
    #[serde(rename = "InvoiceId")]
    pub invoice_id: Option<String>,
    #[serde(rename = "InvoiceNo")]
    pub invoice_no: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PurchaseInvoiceResponse {
    #[serde(rename = "BillId")]
    pub bill_id: Option<String>,
    #[serde(rename = "BillNo")]
    pub bill_no: Option<String>,
}

/// Unified success ID returned from submission
#[derive(Debug, Serialize)]
pub struct InvoiceId {
    pub id: String,
    pub number: Option<String>,
}

/// Alias for purchase invoice result
pub type BillId = InvoiceId;
