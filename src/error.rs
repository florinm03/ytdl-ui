use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use log::error;

#[derive(Debug)]
pub enum AppError {
    Template(askama::Error),
    Io(std::io::Error),
    Lock,
}

impl From<askama::Error> for AppError {
    fn from(err: askama::Error) -> Self {
        Self::Template(err)
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Template(e) => {
                error!("template render failed: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Template error").into_response()
            }
            AppError::Io(e) => {
                error!("command/io failed: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal I/O error").into_response()
            }
            AppError::Lock => {
                error!("settings lock poisoned");
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal state error").into_response()
            }
        }
    }
}
