use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::extraction::ExtractionError;
use crate::merit::MeritError;

#[derive(Debug)]
pub enum AppError {
    Extraction(ExtractionError),
    Merit(MeritError),
    Mapping(MappingError),
    InvalidInput(String),
    ServiceUnavailable(String),
}

#[derive(Debug, thiserror::Error)]
pub enum MappingError {
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("transform error: {0}")]
    Transform(String),
    #[error("tax rate not found for {0}%")]
    TaxNotFound(String),
}

#[derive(Serialize)]
struct ErrorEnvelope {
    code: &'static str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<Vec<FieldError>>,
}

#[derive(Serialize)]
pub struct FieldError {
    pub field: String,
    pub issue: String,
}

impl From<ExtractionError> for AppError {
    fn from(e: ExtractionError) -> Self {
        AppError::Extraction(e)
    }
}

impl From<MeritError> for AppError {
    fn from(e: MeritError) -> Self {
        AppError::Merit(e)
    }
}

impl From<MappingError> for AppError {
    fn from(e: MappingError) -> Self {
        AppError::Mapping(e)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, envelope) = match self {
            AppError::Extraction(ref e) => {
                let status = match e {
                    ExtractionError::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
                    ExtractionError::AuthError(_) => StatusCode::UNAUTHORIZED,
                    ExtractionError::Timeout => StatusCode::GATEWAY_TIMEOUT,
                    _ => StatusCode::UNPROCESSABLE_ENTITY,
                };
                (
                    status,
                    ErrorEnvelope {
                        code: e.code(),
                        message: e.to_string(),
                        fields: None,
                    },
                )
            }
            AppError::Merit(ref e) => {
                let status = match e {
                    MeritError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
                    MeritError::AuthFailed => StatusCode::UNAUTHORIZED,
                    MeritError::Timeout => StatusCode::GATEWAY_TIMEOUT,
                    _ => StatusCode::BAD_GATEWAY,
                };
                (
                    status,
                    ErrorEnvelope {
                        code: e.code(),
                        message: e.to_string(),
                        fields: None,
                    },
                )
            }
            AppError::Mapping(e) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                ErrorEnvelope {
                    code: "validation_error",
                    message: e.to_string(),
                    fields: None,
                },
            ),
            AppError::InvalidInput(msg) => (
                StatusCode::BAD_REQUEST,
                ErrorEnvelope {
                    code: "validation_error",
                    message: msg,
                    fields: None,
                },
            ),
            AppError::ServiceUnavailable(msg) => (
                StatusCode::SERVICE_UNAVAILABLE,
                ErrorEnvelope {
                    code: "service_unavailable",
                    message: msg,
                    fields: None,
                },
            ),
        };

        (status, axum::Json(envelope)).into_response()
    }
}
