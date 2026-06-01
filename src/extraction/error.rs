#[derive(Debug, thiserror::Error)]
pub enum ExtractionError {
    #[error("AI service request failed: {0}")]
    RequestFailed(String),

    #[error("Could not parse invoice data from AI response. ({0})")]
    InvalidJson(String),

    #[error("AI could not extract any invoice data from this PDF.")]
    EmptyResult,

    #[error("AI extraction is not available — API key not configured.")]
    NoApiKey,

    #[error("AI extraction timed out. Please try again.")]
    Timeout,

    #[error("{0}")]
    RateLimited(String),

    #[error("{0}")]
    AuthError(String),
}

impl ExtractionError {
    /// Returns an error code the frontend can use to distinguish error types.
    pub fn code(&self) -> &'static str {
        match self {
            ExtractionError::RateLimited(_) => "rate_limited",
            ExtractionError::AuthError(_) => "auth_error",
            ExtractionError::Timeout => "timeout",
            ExtractionError::NoApiKey => "no_api_key",
            ExtractionError::EmptyResult => "empty_result",
            ExtractionError::InvalidJson(_) => "parse_error",
            ExtractionError::RequestFailed(_) => "request_failed",
        }
    }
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
