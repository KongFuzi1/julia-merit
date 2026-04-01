#[derive(Debug, thiserror::Error)]
pub enum ExtractionError {
    #[error("AI service request failed: {0}")]
    RequestFailed(String),

    #[error("Could not parse invoice data. Please fill the form manually. ({0})")]
    InvalidJson(String),

    #[error("Could not extract invoice data. Please fill the form manually.")]
    EmptyResult,

    #[error("AI extraction is not available — API key not configured.")]
    NoApiKey,

    #[error("AI extraction timed out. Please try again.")]
    Timeout,
}

impl From<reqwest::Error> for ExtractionError {
    fn from(e: reqwest::Error) -> Self {
        if e.is_timeout() {
            ExtractionError::Timeout
        } else {
            ExtractionError::RequestFailed(e.to_string())
        }
    }
}
