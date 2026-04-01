use base64::Engine;
use reqwest::Client;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, info, warn};

use super::error::ExtractionError;
use super::types::{ExtractedInvoice, ExtractionInput};
use super::InvoiceExtractor;

pub struct AnthropicExtractor {
    client: Client,
    api_key: SecretString,
    model: String,
    prompt: String,
}

impl AnthropicExtractor {
    pub fn new(api_key: SecretString, model: String, prompt: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("failed to build HTTP client");

        Self {
            client,
            api_key,
            model,
            prompt,
        }
    }
}

#[async_trait::async_trait]
impl InvoiceExtractor for AnthropicExtractor {
    async fn extract(&self, input: ExtractionInput<'_>) -> Result<ExtractedInvoice, ExtractionError> {
        if self.api_key.expose_secret().is_empty() {
            return Err(ExtractionError::NoApiKey);
        }

        let filename = input.filename.unwrap_or("invoice.pdf");
        info!(filename, model = %self.model, "starting AI extraction");

        let b64_pdf = base64::engine::general_purpose::STANDARD.encode(input.bytes);

        let request_body = AnthropicRequest {
            model: &self.model,
            max_tokens: 4096,
            system: &self.prompt,
            messages: vec![Message {
                role: "user",
                content: vec![ContentBlock::Document {
                    source: DocumentSource {
                        type_field: "base64",
                        media_type: "application/pdf",
                        data: &b64_pdf,
                    },
                }],
            }],
        };

        let start = std::time::Instant::now();

        let response = self
            .client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", self.api_key.expose_secret())
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        let status = response.status();
        let body = response.text().await?;

        let elapsed = start.elapsed();
        info!(status = %status, duration_ms = elapsed.as_millis() as u64, "AI extraction response");

        if !status.is_success() {
            warn!(status = %status, "AI extraction failed");
            return Err(ExtractionError::RequestFailed(format!(
                "Anthropic API returned {status}"
            )));
        }

        let api_response: AnthropicResponse = serde_json::from_str(&body)
            .map_err(|e| ExtractionError::InvalidJson(format!("response parse error: {e}")))?;

        let text = api_response
            .content
            .into_iter()
            .find_map(|block| {
                if let ResponseBlock::Text { text } = block {
                    Some(text)
                } else {
                    None
                }
            })
            .ok_or_else(|| ExtractionError::InvalidJson("no text block in response".into()))?;

        debug!(raw_text_len = text.len(), "extraction raw text received");

        // Strip markdown fences if present
        let json_str = strip_markdown_fences(&text);

        let invoice: ExtractedInvoice = serde_json::from_str(json_str)
            .map_err(|e| ExtractionError::InvalidJson(format!("invoice parse error: {e}")))?;

        // FR13: extraction is failed if missing both invoice number and all line items
        if invoice.invoice_number.is_none() && invoice.line_items.is_empty() {
            return Err(ExtractionError::EmptyResult);
        }

        info!(
            invoice_type = %invoice.invoice_type,
            line_items = invoice.line_items.len(),
            "extraction succeeded"
        );

        Ok(invoice)
    }
}

fn strip_markdown_fences(text: &str) -> &str {
    let trimmed = text.trim();
    if trimmed.starts_with("```") {
        // Find end of first line (```json or ```)
        let after_first_fence = trimmed
            .find('\n')
            .map(|i| &trimmed[i + 1..])
            .unwrap_or(trimmed);
        // Strip trailing fence
        if let Some(end) = after_first_fence.rfind("```") {
            return after_first_fence[..end].trim();
        }
        return after_first_fence.trim();
    }
    trimmed
}

// --- Anthropic API types ---

#[derive(Serialize)]
struct AnthropicRequest<'a> {
    model: &'a str,
    max_tokens: u32,
    system: &'a str,
    messages: Vec<Message<'a>>,
}

#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: Vec<ContentBlock<'a>>,
}

#[derive(Serialize)]
#[serde(tag = "type")]
enum ContentBlock<'a> {
    #[serde(rename = "document")]
    Document { source: DocumentSource<'a> },
}

#[derive(Serialize)]
struct DocumentSource<'a> {
    #[serde(rename = "type")]
    type_field: &'a str,
    media_type: &'a str,
    data: &'a str,
}

#[derive(Deserialize)]
struct AnthropicResponse {
    content: Vec<ResponseBlock>,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum ResponseBlock {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(other)]
    Other,
}
