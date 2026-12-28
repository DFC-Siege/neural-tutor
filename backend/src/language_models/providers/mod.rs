pub mod answer_length;
mod anthropic;
mod claude_code;
mod openai_compatible;
pub mod web_search;

use axum::http::StatusCode;
use base64::{Engine, prelude::BASE64_STANDARD};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use thiserror::Error;

use self::{
    answer_length::AnswerLength,
    claude_code::ClaudeCodeTools,
    openai_compatible::{ChatCompletionEndpoint, Thinking},
};
use super::connection::LanguageModelConnection;
use crate::server::{
    application_error::ApplicationError,
    configuration::{ClaudeCodeAccess, Configuration, NetworkAccess},
    public_network::HttpClientError,
};

#[derive(Clone, Copy)]
pub struct ProviderAccess {
    network: NetworkAccess,
    claude_code: ClaudeCodeAccess,
}

impl ProviderAccess {
    pub fn of_server(configuration: &Configuration) -> Self {
        Self {
            network: configuration.language_model_network_access,
            claude_code: configuration.claude_code,
        }
    }

    fn require_claude_code(self) -> Result<(), LanguageModelError> {
        match self.claude_code {
            ClaudeCodeAccess::Enabled => Ok(()),
            ClaudeCodeAccess::Disabled => Err(LanguageModelError::Rejected(
                "Claude Code is turned off on this server".to_owned(),
            )),
        }
    }
}

pub struct LanguageModelPrompt {
    pub instructions: String,
    pub message: String,
    pub images: Vec<PromptImage>,
}

pub struct PromptImage {
    pub content_type: &'static str,
    pub data: Vec<u8>,
}

impl PromptImage {
    fn encode(&self) -> String {
        BASE64_STANDARD.encode(&self.data)
    }
}

#[derive(Debug, Error)]
pub enum LanguageModelError {
    #[error("The language model could not be reached: {0}")]
    Unreachable(String),
    #[error("The language model took too long to answer")]
    TimedOut,
    #[error("The language model rejected the request: {0}")]
    Rejected(String),
    #[error("The language model rejected the request: {message}")]
    RejectedWithStatus { status: StatusCode, message: String },
    #[error("The language model gave an unusable answer: {0}")]
    UnusableAnswer(String),
    #[error(transparent)]
    HttpClient(#[from] HttpClientError),
}

impl From<LanguageModelError> for ApplicationError {
    fn from(error: LanguageModelError) -> Self {
        match error {
            LanguageModelError::RejectedWithStatus { status, message } => {
                Self::LanguageModelRejected { status, message }
            }
            _ => Self::LanguageModelFailed(error.to_string()),
        }
    }
}

pub async fn request_structured_answer<Answer: DeserializeOwned + JsonSchema>(
    connection: &LanguageModelConnection,
    access: ProviderAccess,
    prompt: LanguageModelPrompt,
    length: AnswerLength,
) -> Result<Answer, LanguageModelError> {
    match connection {
        LanguageModelConnection::Anthropic {
            api_key,
            model_name,
        } => {
            let client = anthropic::create_client(api_key.as_str(), length)?;
            anthropic::request_answer(&client, model_name.as_str(), prompt, length).await
        }
        LanguageModelConnection::ClaudeCode { model_name } => {
            access.require_claude_code()?;
            claude_code::request_answer(model_name, prompt, ClaudeCodeTools::None, length).await
        }
        LanguageModelConnection::Ollama {
            base_url,
            model_name,
        } => {
            let endpoint = ChatCompletionEndpoint {
                base_url,
                api_key: None,
                model_name,
                thinking: Thinking::Disabled,
            };
            openai_compatible::request_answer(endpoint, access.network, prompt, length).await
        }
        LanguageModelConnection::OpenAiCompatible {
            base_url,
            api_key,
            model_name,
        } => {
            let endpoint = ChatCompletionEndpoint {
                base_url,
                api_key: api_key.as_ref(),
                model_name,
                thinking: Thinking::ProviderDefault,
            };
            openai_compatible::request_answer(endpoint, access.network, prompt, length).await
        }
    }
}
