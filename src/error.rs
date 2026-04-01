use axum::{Json, extract::multipart::MultipartError, http::StatusCode, response::IntoResponse};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("resource not found: {0}")]
    NotFound(String),

    #[error("invalid login")]
    InvalidLogin(),

    #[error("invalid token")]
    InvalidToken(),

    #[error("Error multipart")]
    ErrorMultipart(#[from] MultipartError),

    #[error("IO Error")]
    IoError(#[from] std::io::Error)
}

#[derive(serde::Serialize)]
struct ErrorResponse {
    status: u16,
    message: String
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, data) = match &self {
            AppError::DatabaseError(e)=>{
                eprintln!("database error: {}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ErrorResponse {
                        status: 99,
                        message: "a database error occurred".to_string()
                    }
                )
            },
            AppError::NotFound(e)=>{
                eprintln!("not found error: {}", e);
                (
                    StatusCode::NOT_FOUND,
                    ErrorResponse {
                        status: 404,
                        message: format!("resource not found {}", e)
                    }
                )
            },
            AppError::InvalidLogin()=>{
                (
                    StatusCode::UNAUTHORIZED,
                    ErrorResponse {
                        status: 401,
                        message: "invalid username or password".to_string()
                    }
                )
            },
            AppError::InvalidToken()=>{
                (
                    StatusCode::UNAUTHORIZED,
                    ErrorResponse {
                        status: 401,
                        message: "invalid or missing token".to_string()
                    }
                )
            },
            AppError::ErrorMultipart(e)=>{
                (
                    StatusCode::BAD_REQUEST,
                    ErrorResponse {
                        status: 404,
                        message: e.to_string()
                    }
                )
            },
            AppError::IoError(e)=>{
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ErrorResponse {
                        status: 500,
                        message: e.to_string()
                    }
                )
            }
        };
        let body = Json(data);
        (status, body).into_response()
    }
}