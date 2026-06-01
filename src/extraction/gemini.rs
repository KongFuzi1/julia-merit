use base64::Engine;
use reqwest::Client;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, info, warn};

use super::error::ExtractionError;
use super::types::{ExtractedInvoice, ExtractionInput, ExtractionResult, UsageMetadata};
use super::InvoiceExtractor;

pub struct GeminiExtractor {
    client: Client,
    api_key: SecretString,
    model: String,
    prompt: String,
}

impl GeminiExtractor {
    pub fn new(api_key: SecretString, model: String, prompt: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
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
impl InvoiceExtractor for GeminiExtractor {
    async fn extract(&self, input: ExtractionInput<'_>) -> Result<ExtractionResult, ExtractionError> {
        if self.api_key.expose_secret().is_empty() {
            return Err(ExtractionError::NoApiKey);
        }

        let filename = input.filename.unwrap_or("invoice.pdf");
        info!(filename, model = %self.model, "starting Gemini extraction");

        let b64_pdf = base64::engine::general_purpose::STANDARD.encode(input.bytes);

        let request_body = GeminiRequest {
            contents: vec![Content {
                parts: vec![
                    Part::Text {
                        text: &self.prompt,
                    },
                    Part::InlineData {
                        inline_data: InlineData {
                            mime_type: "application/pdf",
                            data: &b64_pdf,
                        },
                    },
                ],
            }],
            generation_config: Some(GenerationConfig {
                response_mime_type: "application/json",
            }),
        };

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model,
            self.api_key.expose_secret()
        );

        let start = std::time::Instant::now();

        let response = self
            .client
            .post(&url)
            .header("content-type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        let status = response.status();
        let body = response.text().await?;
        let elapsed = start.elapsed();

        info!(status = %status, duration_ms = elapsed.as_millis() as u64, "Gemini extraction response");

        if !status.is_success() {
            warn!(status = %status, "Gemini extraction failed");
            warn!(body = %body, "Gemini error response");

            if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
                return Err(ExtractionError::RateLimited(
                    "Gemini rate limit exceeded. Wait a moment before retrying.".into()
                ));
            }
            if status == reqwest::StatusCode::FORBIDDEN || status == reqwest::StatusCode::UNAUTHORIZED {
                return Err(ExtractionError::AuthError(
                    "Gemini API key is invalid or has insufficient permissions.".into()
                ));
            }
            return Err(ExtractionError::RequestFailed(format!(
                "Gemini API returned {status}"
            )));
        }

        let api_response: GeminiResponse = serde_json::from_str(&body)
            .map_err(|e| ExtractionError::InvalidJson(format!("response parse error: {e}")))?;

        // Extract usage metadata from Gemini response
        let usage = api_response.usage_metadata.as_ref();
        let usage_meta = UsageMetadata {
            input_tokens: usage.map(|u| u.prompt_token_count).unwrap_or(0),
            output_tokens: usage.map(|u| u.candidates_token_count).unwrap_or(0),
            model: self.model.clone(),
            duration_ms: elapsed.as_millis() as u64,
        };

        info!(
            input_tokens = usage_meta.input_tokens,
            output_tokens = usage_meta.output_tokens,
            "Gemini token usage"
        );

        let text = api_response
            .candidates
            .and_then(|c| c.into_iter().next())
            .and_then(|c| c.content)
            .and_then(|c| c.parts)
            .and_then(|p| p.into_iter().next())
            .and_then(|p| p.text)
            .ok_or_else(|| ExtractionError::InvalidJson("no text in Gemini response".into()))?;

        debug!(raw_text_len = text.len(), "extraction raw text received");

        // Strip markdown fences if present (Gemini sometimes adds them despite JSON mode)
        let json_str = strip_markdown_fences(&text);

        let mut invoice: ExtractedInvoice = serde_json::from_str(json_str)
            .map_err(|e| ExtractionError::InvalidJson(format!("invoice parse error: {e}")))?;

        // FR13: extraction is failed if missing both invoice number and all line items
        if invoice.invoice_number.is_none() && invoice.line_items.is_empty() {
            return Err(ExtractionError::EmptyResult);
        }

        super::fill_due_date(&mut invoice);

        info!(
            invoice_type = %invoice.invoice_type,
            line_items = invoice.line_items.len(),
            "extraction succeeded"
        );

        Ok(ExtractionResult {
            invoice,
            usage: usage_meta,
        })
    }
}

fn strip_markdown_fences(text: &str) -> &str {
    let trimmed = text.trim();
    if trimmed.starts_with("```") {
        let after_first_fence = trimmed
            .find('\n')
            .map(|i| &trimmed[i + 1..])
            .unwrap_or(trimmed);
        if let Some(end) = after_first_fence.rfind("```") {
            return after_first_fence[..end].trim();
        }
        return after_first_fence.trim();
    }
    trimmed
}

// --- Gemini API types ---

#[derive(Serialize)]
struct GeminiRequest<'a> {
    contents: Vec<Content<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    generation_config: Option<GenerationConfig>,
}

#[derive(Serialize)]
struct Content<'a> {
    parts: Vec<Part<'a>>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Part<'a> {
    Text { text: &'a str },
    InlineData { inline_data: InlineData<'a> },
}

#[derive(Serialize)]
struct InlineData<'a> {
    mime_type: &'a str,
    data: &'a str,
}

#[derive(Serialize)]
struct GenerationConfig {
    #[serde(rename = "responseMimeType")]
    response_mime_type: &'static str,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<Candidate>>,
    #[serde(rename = "usageMetadata")]
    usage_metadata: Option<GeminiUsageMetadata>,
}

#[derive(Deserialize)]
struct GeminiUsageMetadata {
    #[serde(rename = "promptTokenCount", default)]
    prompt_token_count: u64,
    #[serde(rename = "candidatesTokenCount", default)]
    candidates_token_count: u64,
}

#[derive(Deserialize)]
struct Candidate {
    content: Option<CandidateContent>,
}

#[derive(Deserialize)]
struct CandidateContent {
    parts: Option<Vec<ResponsePart>>,
}

#[derive(Deserialize)]
struct ResponsePart {
    text: Option<String>,
}
