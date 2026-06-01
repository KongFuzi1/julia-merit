use base64::Engine;
use hmac::{Hmac, Mac};
use reqwest::Client;
use secrecy::{ExposeSecret, SecretString};
use sha2::Sha256;
use std::time::Duration;
use tracing::{info, warn};

use super::error::MeritError;
use super::types::*;
use super::AccountingClient;

type HmacSha256 = Hmac<Sha256>;

pub struct MeritHttpClient {
    client: Client,
    base_url: String,
    api_id: SecretString,
    api_key: SecretString,
}

impl MeritHttpClient {
    pub fn new(base_url: String, api_id: SecretString, api_key: SecretString) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("failed to build HTTP client");

        Self {
            client,
            base_url,
            api_id,
            api_key,
        }
    }

    /// Build a signed URL for a Merit API request.
    /// Merit authentication: signature = base64(HMAC-SHA256(apiKey_as_ascii_bytes, apiId + timestamp + body))
    fn sign_url(&self, endpoint: &str, body: &str) -> String {
        let api_id = self.api_id.expose_secret();
        let api_key = self.api_key.expose_secret();
        let timestamp = chrono::Utc::now().format("%Y%m%d%H%M%S").to_string();

        // Data to sign = apiId + timestamp + body (UTF-8 bytes)
        let signable = format!("{api_id}{timestamp}{body}");

        // HMAC key = API key as raw ASCII bytes (NOT base64-decoded)
        let mut mac =
            HmacSha256::new_from_slice(api_key.as_bytes()).expect("HMAC can take key of any size");
        mac.update(signable.as_bytes());
        let signature = base64::engine::general_purpose::STANDARD.encode(mac.finalize().into_bytes());
        let encoded_signature = urlencoding::encode(&signature);

        format!(
            "{}/{}?apiId={}&timestamp={}&signature={}",
            self.base_url, endpoint, api_id, timestamp, encoded_signature
        )
    }

    /// POST to a Merit endpoint with signed authentication.
    /// Handles Merit's inconsistent response patterns.
    async fn post_signed<T: serde::de::DeserializeOwned>(
        &self,
        endpoint: &str,
        body: &str,
    ) -> Result<T, MeritError> {
        let url = self.sign_url(endpoint, body);

        let start = std::time::Instant::now();

        let response = self
            .client
            .post(&url)
            .header("content-type", "application/json")
            .body(body.to_owned())
            .send()
            .await?;

        let status = response.status();
        let rate_remaining = response
            .headers()
            .get("x-ratelimit-remaining")
            .and_then(|v| v.to_str().ok())
            .map(String::from);

        let response_body = response.text().await?;
        let elapsed = start.elapsed();

        info!(
            endpoint,
            status = status.as_u16(),
            duration_ms = elapsed.as_millis() as u64,
            rate_limit_remaining = rate_remaining.as_deref().unwrap_or("unknown"),
            "Merit API response"
        );

        // Handle error status codes
        match status.as_u16() {
            429 => return Err(MeritError::RateLimited),
            401 => return Err(MeritError::AuthFailed),
            400 if response_body.is_empty() => return Err(MeritError::AuthFailed),
            400 => {
                let msg = extract_merit_error_message(&response_body);
                warn!(
                    endpoint,
                    error_message = %msg,
                    raw_body = %response_body,
                    "Merit rejected request with 400"
                );
                return Err(MeritError::Rejected(msg));
            }
            200 => {
                // Merit returns 200 for success AND for some errors (200 + stacktrace).
                // Always parse the body — never trust the status alone.
                if response_body.contains("StackTrace")
                    || response_body.contains("System.Exception")
                    || response_body.contains("at Merit.")
                {
                    warn!(
                        endpoint,
                        "Merit returned 200 with stacktrace — treating as error"
                    );
                    // Try to extract a readable error from the stacktrace
                    let msg = extract_merit_error_message(&response_body);
                    return Err(MeritError::Rejected(msg));
                }
            }
            _ => {
                return Err(MeritError::UnexpectedResponse {
                    status: status.as_u16(),
                    body: response_body,
                });
            }
        }

        // Parse successful response
        serde_json::from_str(&response_body).map_err(|e| MeritError::UnexpectedResponse {
            status: status.as_u16(),
            body: format!("JSON parse error: {e}. Body: {response_body}"),
        })
    }
}

/// Try to extract a human-readable error from a Merit stacktrace response.
fn extract_merit_error_message(body: &str) -> String {
    // Merit sometimes includes a "Message" field in error responses
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(msg) = val.get("Message").and_then(|m| m.as_str()) {
            return msg.to_string();
        }
    }
    // Fallback: take the first line of the response (usually the exception message)
    body.lines()
        .next()
        .unwrap_or("Merit returned an unexpected error")
        .chars()
        .take(200)
        .collect()
}

#[async_trait::async_trait]
impl AccountingClient for MeritHttpClient {
    async fn get_taxes(&self) -> Result<Vec<TaxEntry>, MeritError> {
        let body = "{}";
        let url = self.sign_url("gettaxes", body);

        let start = std::time::Instant::now();
        let response = self
            .client
            .get(&url)
            .header("content-type", "application/json")
            .body(body.to_owned())
            .send()
            .await?;

        let status = response.status();
        let response_body = response.text().await?;
        let elapsed = start.elapsed();

        info!(
            endpoint = "gettaxes",
            status = status.as_u16(),
            duration_ms = elapsed.as_millis() as u64,
            "Merit tax rates response"
        );

        if !status.is_success() {
            return Err(MeritError::UnexpectedResponse {
                status: status.as_u16(),
                body: response_body,
            });
        }

        let taxes: Vec<TaxEntry> =
            serde_json::from_str(&response_body).map_err(|e| MeritError::UnexpectedResponse {
                status: status.as_u16(),
                body: format!("Tax parse error: {e}. Body: {response_body}"),
            })?;

        Ok(taxes)
    }

    async fn submit_sales_invoice(
        &self,
        invoice: SalesInvoice,
    ) -> Result<InvoiceId, MeritError> {
        let body = serde_json::to_string(&invoice).map_err(|e| {
            MeritError::RequestFailed(format!("failed to serialize sales invoice: {e}"))
        })?;

        let resp: SalesInvoiceResponse = self.post_signed("sendinvoice", &body).await?;

        Ok(InvoiceId {
            id: resp.invoice_id.unwrap_or_default(),
            number: resp.invoice_no,
        })
    }

    async fn submit_purchase_invoice(
        &self,
        invoice: PurchaseInvoice,
    ) -> Result<BillId, MeritError> {
        let body = serde_json::to_string(&invoice).map_err(|e| {
            MeritError::RequestFailed(format!("failed to serialize purchase invoice: {e}"))
        })?;

        let resp: PurchaseInvoiceResponse = self.post_signed("sendpurchinvoice", &body).await?;

        Ok(BillId {
            id: resp.bill_id.unwrap_or_default(),
            number: resp.bill_no,
        })
    }
}
