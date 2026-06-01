use axum::extract::{Multipart, State};
use axum::Json;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::errors::AppError;
use crate::extraction::{ExtractedInvoice, ExtractionInput, UsageMetadata};
use crate::mapping;
use crate::merit::tax_cache::resolve_tax_id;
use crate::merit::types::TaxEntry;
use crate::types::InvoiceType;
use crate::{AppState, TaxCacheStatus};

async fn snapshot_tax_cache(state: &AppState) -> Result<Vec<TaxEntry>, AppError> {
    let guard = state.tax_cache.read().await;
    match &*guard {
        TaxCacheStatus::Loaded(taxes) => Ok(taxes.clone()),
        TaxCacheStatus::Loading => Err(AppError::ServiceUnavailable(
            "Merit tax rates are still loading. Try again in a few seconds.".into(),
        )),
        TaxCacheStatus::Failed(e) => Err(AppError::ServiceUnavailable(format!(
            "Cannot connect to Merit Aktiva: {e}. Check your Merit API ID and Key, then restart the app."
        ))),
    }
}

const MAX_PDF_SIZE: usize = 10 * 1024 * 1024; // 10 MB

// --- Parse endpoint ---

#[derive(Serialize)]
pub struct ParseResponse {
    pub invoice_type: InvoiceType,
    pub data: ExtractedInvoice,
    pub usage: UsageMetadata,
}

pub async fn parse_invoice(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<ParseResponse>, AppError> {
    let mut pdf_bytes: Option<Vec<u8>> = None;
    let mut filename: Option<String> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::InvalidInput(format!("multipart error: {e}")))?
    {
        if field.name() == Some("file") {
            filename = field.file_name().map(String::from);
            let bytes = field
                .bytes()
                .await
                .map_err(|e| AppError::InvalidInput(format!("failed to read file: {e}")))?;

            if bytes.len() > MAX_PDF_SIZE {
                return Err(AppError::InvalidInput(
                    "File too large. Maximum size is 10 MB.".into(),
                ));
            }

            // Validate PDF magic bytes
            if !bytes.starts_with(b"%PDF-") {
                return Err(AppError::InvalidInput(
                    "Only PDF files are accepted.".into(),
                ));
            }

            pdf_bytes = Some(bytes.to_vec());
        }
    }

    let bytes = pdf_bytes.ok_or_else(|| AppError::InvalidInput("No file uploaded.".into()))?;

    info!(
        size_bytes = bytes.len(),
        filename = filename.as_deref().unwrap_or("unknown"),
        "PDF uploaded, starting extraction"
    );

    let input = ExtractionInput {
        bytes: &bytes,
        filename: filename.as_deref(),
    };

    let result = state.extractor.extract(input).await?;

    Ok(Json(ParseResponse {
        invoice_type: result.invoice.invoice_type,
        data: result.invoice,
        usage: result.usage,
    }))
}

// --- Submit endpoint ---

#[derive(Deserialize)]
pub struct SubmitRequest {
    #[serde(flatten)]
    pub data: ExtractedInvoice,
}

#[derive(Serialize)]
pub struct SubmitResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

pub async fn submit_sales(
    State(state): State<AppState>,
    Json(req): Json<SubmitRequest>,
) -> Result<Json<SubmitResponse>, AppError> {
    info!("submitting sales invoice to Merit");

    let taxes = snapshot_tax_cache(&state).await?;
    let tax_resolver = move |pct: Decimal| -> Option<String> {
        resolve_tax_id(&taxes, pct)
    };

    let merit_invoice = mapping::to_sales_invoice(&req.data, &tax_resolver)?;
    let result = state.accounting.submit_sales_invoice(merit_invoice).await?;

    info!(invoice_id = %result.id, "sales invoice submitted successfully");

    Ok(Json(SubmitResponse {
        invoice_id: Some(result.id),
        bill_id: None,
        number: result.number,
    }))
}

pub async fn submit_purchase(
    State(state): State<AppState>,
    Json(req): Json<SubmitRequest>,
) -> Result<Json<SubmitResponse>, AppError> {
    info!("submitting purchase invoice to Merit");

    let taxes = snapshot_tax_cache(&state).await?;
    let tax_resolver = move |pct: Decimal| -> Option<String> {
        resolve_tax_id(&taxes, pct)
    };

    let merit_invoice = mapping::to_purchase_invoice(&req.data, &tax_resolver)?;
    let result = state
        .accounting
        .submit_purchase_invoice(merit_invoice)
        .await?;

    info!(bill_id = %result.id, "purchase invoice submitted successfully");

    Ok(Json(SubmitResponse {
        invoice_id: None,
        bill_id: Some(result.id),
        number: result.number,
    }))
}

// --- Health endpoints ---

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

#[derive(Serialize)]
pub struct ReadyResponse {
    pub status: &'static str,
    pub tax_rates_loaded: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub async fn ready(State(state): State<AppState>) -> Json<ReadyResponse> {
    let guard = state.tax_cache.read().await;
    match &*guard {
        TaxCacheStatus::Loaded(taxes) => Json(ReadyResponse {
            status: "ready",
            tax_rates_loaded: taxes.len(),
            error: None,
        }),
        TaxCacheStatus::Loading => Json(ReadyResponse {
            status: "loading",
            tax_rates_loaded: 0,
            error: None,
        }),
        TaxCacheStatus::Failed(e) => Json(ReadyResponse {
            status: "failed",
            tax_rates_loaded: 0,
            error: Some(e.clone()),
        }),
    }
}

// --- Tax rates endpoint (for frontend) ---

#[derive(Serialize)]
pub struct TaxRateInfo {
    pub id: String,
    pub code: String,
    pub name: String,
    pub percentage: Decimal,
}

pub async fn get_tax_rates(
    State(state): State<AppState>,
) -> Result<Json<Vec<TaxRateInfo>>, AppError> {
    let taxes = snapshot_tax_cache(&state).await?;
    let rates: Vec<TaxRateInfo> = taxes
        .iter()
        .map(|t| TaxRateInfo {
            id: t.id.clone(),
            code: t.code.clone(),
            name: t.name.clone(),
            percentage: t.tax_pct,
        })
        .collect();
    Ok(Json(rates))
}
