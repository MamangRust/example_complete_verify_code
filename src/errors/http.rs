use crate::errors::{repository::RepositoryError, service::ServiceError};
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub status: String,
    pub message: String,
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Service(#[from] ServiceError),

    #[error("Unhandled error: {0}")]
    Unhandled(String),
}

impl From<AppError> for ErrorResponse {
    fn from(error: AppError) -> Self {
        let message = match &error {
            AppError::Service(err) => match err {
                ServiceError::InvalidCredentials => err.to_string(),
                ServiceError::Validation(_) => err.to_string(),
                ServiceError::Repo(repo_err) => match repo_err {
                    RepositoryError::NotFound => repo_err.to_string(),
                    _ => repo_err.to_string(),
                },
                _ => err.to_string(),
            },
            AppError::Unhandled(msg) => msg.clone(),
        };

        ErrorResponse {
            status: "error".to_string(),
            message,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::Service(err) => match err {
                ServiceError::InvalidCredentials => StatusCode::UNAUTHORIZED,
                ServiceError::Validation(_) => StatusCode::BAD_REQUEST,
                ServiceError::Repo(RepositoryError::NotFound) => StatusCode::NOT_FOUND,
                ServiceError::Repo(_) => StatusCode::INTERNAL_SERVER_ERROR,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            },
            AppError::Unhandled(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        let body = Json(ErrorResponse::from(self));
        (status, body).into_response()
    }
}
