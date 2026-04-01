#[derive(Debug, thiserror::Error)]
pub enum MeritError {
    #[error("Merit API request failed: {0}")]
    RequestFailed(String),

    #[error("Merit rejected the invoice: {0}")]
    Rejected(String),

    #[error("Merit returned an unexpected response (HTTP {status}): {body}")]
    UnexpectedResponse { status: u16, body: String },

    #[error("Merit API rate limit exceeded. Please wait and try again.")]
    RateLimited,

    #[error("Merit API authentication failed. Check API credentials.")]
    AuthFailed,

    #[error("Merit API request timed out. Please try again.")]
    Timeout,
}

impl From<reqwest::Error> for MeritError {
    fn from(e: reqwest::Error) -> Self {
        if e.is_timeout() {
            MeritError::Timeout
        } else {
            MeritError::RequestFailed(e.to_string())
        }
    }
}
