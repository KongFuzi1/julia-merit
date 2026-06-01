use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::types::InvoiceType;

/// Domain model returned by the AI extraction module.
/// This is NOT Merit-shaped — it uses the application's own field names.
/// The mapping module converts this to Merit payloads.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedInvoice {
    pub invoice_type: InvoiceType,
    pub invoice_number: Option<String>,
    pub doc_date: Option<String>,
    pub due_date: Option<String>,
    /// Number of days for payment (e.g. "30 days net" → 30). Used to calculate due_date if missing.
    #[serde(default)]
    pub payment_terms_days: Option<u32>,
    pub currency: Option<String>,
    pub vendor_or_customer: Option<ExtractedParty>,
    pub line_items: Vec<ExtractedLineItem>,
    pub total_amount: Option<Decimal>,
    pub vat_amount: Option<Decimal>,
    pub total_with_vat: Option<Decimal>,
    pub bank_account: Option<String>,
    pub reference_number: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedParty {
    pub name: Option<String>,
    pub reg_no: Option<String>,
    pub vat_reg_no: Option<String>,
    pub country_code: Option<String>,
    pub address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedLineItem {
    pub description: Option<String>,
    pub quantity: Option<Decimal>,
    pub price: Option<Decimal>,
    pub vat_percentage: Option<Decimal>,
}

pub struct ExtractionInput<'a> {
    pub bytes: &'a [u8],
    pub filename: Option<&'a str>,
}

/// Wraps the extracted invoice together with API usage metadata
/// so the frontend can show users what their extraction cost.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionResult {
    pub invoice: ExtractedInvoice,
    pub usage: UsageMetadata,
}

/// Token usage and timing from the AI provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageMetadata {
    /// Tokens consumed by the input (prompt + document)
    pub input_tokens: u64,
    /// Tokens generated in the output
    pub output_tokens: u64,
    /// Which model was used
    pub model: String,
    /// How long the API call took in milliseconds
    pub duration_ms: u64,
}
