use std::result;

use axum::{
    extract::multipart::MultipartError,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use image::ImageError;
use thiserror::Error;
use tokio::{io, task::JoinError};

#[derive(Debug, Error)]
pub enum AppError {
    #[error("That page or game does not exist")]
    NotFound,
    #[error("Cross-site request refused")]
    CrossSite,
    #[error("A profile needs a name")]
    UnnamedProfile,
    #[error("Could not read that image")]
    Image(#[from] ImageError),
    #[error("Upload failed")]
    Upload(#[from] MultipartError),
    #[error("Database error")]
    Database(#[from] sqlx::Error),
    #[error("File error")]
    File(#[from] io::Error),
    #[error("Could not render the page")]
    Render(#[from] askama::Error),
    #[error("Background task failed")]
    Task(#[from] JoinError),
    #[error("Steam lookup failed")]
    Steam(#[from] reqwest::Error),
}

pub type Result<T, E = AppError> = result::Result<T, E>;

impl AppError {
    fn status(&self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::CrossSite => StatusCode::FORBIDDEN,
            Self::UnnamedProfile | Self::Image(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Upload(error) => error.status(),
            Self::Database(_) | Self::File(_) | Self::Render(_) | Self::Task(_) | Self::Steam(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }

    pub fn with_causes(self) -> String {
        format!("{:#}", anyhow::Error::from(self))
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();
        let message = self.with_causes();
        if status.is_server_error() {
            eprintln!("{message}");
        }
        (status, message).into_response()
    }
}
