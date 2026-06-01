pub mod anthropic;
pub mod gemini;
pub mod error;
pub mod types;

pub use error::ExtractionError;
pub use types::{ExtractedInvoice, ExtractionInput, ExtractionResult, UsageMetadata};

use chrono::NaiveDate;

#[async_trait::async_trait]
pub trait InvoiceExtractor: Send + Sync {
    async fn extract(&self, input: ExtractionInput<'_>) -> Result<ExtractionResult, ExtractionError>;
}

/// If the AI returned payment_terms_days but no due_date, calculate due_date from doc_date.
pub fn fill_due_date(invoice: &mut ExtractedInvoice) {
    if invoice.due_date.is_some() {
        return;
    }
    if let (Some(doc_date_str), Some(days)) = (&invoice.doc_date, invoice.payment_terms_days) {
        if let Ok(doc_date) = NaiveDate::parse_from_str(doc_date_str, "%Y-%m-%d") {
            let due = doc_date + chrono::Days::new(days as u64);
            invoice.due_date = Some(due.format("%Y-%m-%d").to_string());
            tracing::info!(
                doc_date = doc_date_str.as_str(),
                payment_terms_days = days,
                due_date = invoice.due_date.as_deref().unwrap(),
                "calculated due_date from payment terms"
            );
        }
    }
}
