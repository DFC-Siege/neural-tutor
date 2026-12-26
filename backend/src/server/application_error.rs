use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;
use tracing::error;

pub type ApplicationResult<T> = Result<T, ApplicationError>;

#[derive(Debug, Error)]
pub enum ApplicationError {
    #[error("{0}")]
    InvalidInput(&'static str),
    #[error("You need to log in")]
    NotLoggedIn,
    #[error("The email or password is incorrect")]
    IncorrectCredentials,
    #[error("An account with this email already exists")]
    EmailAlreadyRegistered,
    #[error("New accounts can only be created by an administrator")]
    RegistrationClosed,
    #[error("This could not be found")]
    NotFound,
    #[error("Connect a language model in the settings first")]
    LanguageModelNotConnected,
    #[error("{0}")]
    LanguageModelFailed(String),
    #[error("The voice could not be reached")]
    SpeechFailed,
    #[error("Something went wrong")]
    Database(#[from] sqlx::Error),
    #[error("Something went wrong")]
    Unexpected(#[from] anyhow::Error),
}

impl ApplicationError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::InvalidInput(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::NotLoggedIn | Self::IncorrectCredentials => StatusCode::UNAUTHORIZED,
            Self::EmailAlreadyRegistered | Self::LanguageModelNotConnected => StatusCode::CONFLICT,
            Self::RegistrationClosed => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::LanguageModelFailed(_) | Self::SpeechFailed => StatusCode::BAD_GATEWAY,
            Self::Database(_) | Self::Unexpected(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for ApplicationError {
    fn into_response(self) -> Response {
        let status_code = self.status_code();
        if status_code.is_server_error() {
            error!(error = ?self, "request failed");
        }
        (status_code, Json(json!({ "message": self.to_string() }))).into_response()
    }
}
