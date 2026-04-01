pub mod anthropic;
pub mod error;
pub mod types;

pub use error::ExtractionError;
pub use types::{ExtractedInvoice, ExtractionInput};

#[async_trait::async_trait]
pub trait InvoiceExtractor: Send + Sync {
    async fn extract(&self, input: ExtractionInput<'_>) -> Result<ExtractedInvoice, ExtractionError>;
}
