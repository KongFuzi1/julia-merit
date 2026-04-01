pub mod client;
pub mod error;
pub mod tax_cache;
pub mod types;

pub use error::MeritError;

use crate::merit::types::{BillId, InvoiceId, PurchaseInvoice, SalesInvoice, TaxEntry};

#[async_trait::async_trait]
pub trait AccountingClient: Send + Sync {
    async fn get_taxes(&self) -> Result<Vec<TaxEntry>, MeritError>;
    async fn submit_sales_invoice(&self, invoice: SalesInvoice) -> Result<InvoiceId, MeritError>;
    async fn submit_purchase_invoice(&self, invoice: PurchaseInvoice) -> Result<BillId, MeritError>;
}
