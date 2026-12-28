use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;
use tracing::error;

pub type ApplicationResult<T> = Result<T, ApplicationError>;

const SCHEMA_TOO_COMPLEX: [&str; 2] = ["Schema is too complex", "grammar is too large"];

#[derive(Debug, Error)]
pub enum ApplicationError {
    #[error("{0}")]
    InvalidInput(&'static str),
    #[error("You need to log in")]
    NotLoggedIn,
    #[error("The email or password is incorrect")]
    IncorrectCredentials,
    #[error("The recovery code does not belong to this email")]
    IncorrectRecoveryCode,
    #[error("Your password was reset. Enter your recovery code to open your lessons")]
    ContentLocked,
    #[error("Choose your own password first")]
    PasswordIsTemporary,
    #[error("An account with this email already exists")]
    EmailAlreadyRegistered,
    #[error("New accounts can only be created by an administrator")]
    RegistrationClosed,
    #[error("This could not be found")]
    NotFound,
    #[error("Connect a language model in the settings first")]
    LanguageModelNotConnected,
    #[error("This server no longer provides you a language model. Choose another in the settings")]
    SharedModelUnavailable,
    #[error("This model is not available for this. Choose another in the settings")]
    SharedModelNotForTask,
    #[error("You used all requests to this language model for this month")]
    SharedModelLimitReached,
    #[error("The language model of this server could not answer. Try again later")]
    SharedModelFailed,
    #[error("{0}")]
    LanguageModelFailed(String),
    #[error("The language model rejected the request: {message}")]
    LanguageModelRejected { status: StatusCode, message: String },
    #[error("The voice could not be reached")]
    SpeechFailed,
    #[error("Something went wrong")]
    Database(#[from] sqlx::Error),
    #[error("Something went wrong")]
    Unexpected(#[from] anyhow::Error),
}

impl ApplicationError {
    pub fn describe_for_log(&self) -> String {
        match self {
            Self::LanguageModelFailed(message) => {
                message.split(": ").next().unwrap_or_default().to_owned()
            }
            Self::LanguageModelRejected { status, message } => {
                let reason = match SCHEMA_TOO_COMPLEX.iter().any(|text| message.contains(text)) {
                    true => "the answer format is too complex",
                    false => "no known reason",
                };
                format!("the language model rejected the request: {status}, {reason}")
            }
            Self::Database(error) => format!("{error:?}"),
            Self::Unexpected(error) => describe_without_address(error),
            _ => self.to_string(),
        }
    }

    fn status_code(&self) -> StatusCode {
        match self {
            Self::InvalidInput(_) | Self::IncorrectRecoveryCode => StatusCode::UNPROCESSABLE_ENTITY,
            Self::ContentLocked => StatusCode::LOCKED,
            Self::PasswordIsTemporary => StatusCode::PRECONDITION_REQUIRED,
            Self::NotLoggedIn | Self::IncorrectCredentials => StatusCode::UNAUTHORIZED,
            Self::EmailAlreadyRegistered
            | Self::LanguageModelNotConnected
            | Self::SharedModelUnavailable
            | Self::SharedModelNotForTask => StatusCode::CONFLICT,
            Self::SharedModelLimitReached => StatusCode::TOO_MANY_REQUESTS,
            Self::RegistrationClosed => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::LanguageModelFailed(_)
            | Self::LanguageModelRejected { .. }
            | Self::SharedModelFailed
            | Self::SpeechFailed => StatusCode::BAD_GATEWAY,
            Self::Database(_) | Self::Unexpected(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for ApplicationError {
    fn into_response(self) -> Response {
        let status_code = self.status_code();
        if status_code.is_server_error() {
            error!(error = %self.describe_for_log(), "request failed");
        }
        (status_code, Json(json!({ "message": self.to_string() }))).into_response()
    }
}

pub fn describe_without_address(error: &anyhow::Error) -> String {
    match error.downcast_ref::<reqwest::Error>() {
        Some(request_error) => {
            let status = request_error.status().map(|status| status.to_string());
            format!("a web request failed: {}", status.unwrap_or_default())
        }
        None => format!("{error:?}"),
    }
}
