use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use tonic_types::StatusExt;
use crate::auth::error::AuthError;
use crate::auth::error_codes::AUTHENTICATION_FAILED;

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub code: String,
    pub message: String,
}

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub body: ErrorResponse,
}

impl ApiError {
    pub fn new(
        status: StatusCode,
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            status,
            body: ErrorResponse {
                code: code.into(),
                message: message.into(),
            },
        }
    }

    pub fn unauthorized(
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            code,
            message,
        )
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_SERVER_ERROR".to_string(),
            message,
        )
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(self.body)).into_response()
    }
}

impl From<tonic::Status> for ApiError {
    fn from(status: tonic::Status) -> Self {
        let reason = status
            .get_details_error_info()
            .map(|info| info.reason)
            .unwrap_or_else(|| "UNKNOWN_ERROR".to_string());

        let http_status = match status.code() {
            tonic::Code::InvalidArgument => StatusCode::BAD_REQUEST,
            tonic::Code::NotFound => StatusCode::NOT_FOUND,
            tonic::Code::AlreadyExists => StatusCode::CONFLICT,

            _ => {
                eprintln!(
                    "[ERROR] Unexpected gRPC error: code={:?}, message={}",
                    status.code(),
                    status.message(),
                );

                return Self::internal("An unexpected error occurred")
            }
        };

        Self::new(
            http_status,
            reason,
            status.message(),
        )
    }
}

impl From<tower_sessions::session::Error> for ApiError {
    fn from(err: tower_sessions::session::Error) -> Self {
        eprintln!("[ERROR] Session error: {err}");

        ApiError::internal("An unexpected error occurred")
    }
}

impl From<AuthError> for ApiError {
    fn from(err: AuthError) -> Self {
        eprintln!("[ERROR] Authentication error: {err}");

        match err {
            AuthError::ProviderConfiguration =>
                ApiError::internal("Authentication provider configuration error"),

            AuthError::InvalidIdToken |
            AuthError::TokenExchange |
            AuthError::MissingIdToken =>
                ApiError::unauthorized(AUTHENTICATION_FAILED, "Authentication failed"),
        }
    }
}