mod anthropic;
mod openai_compatible;
mod public_network;

use std::time::Duration;

use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use thiserror::Error;

use self::openai_compatible::{ChatCompletionEndpoint, Thinking};
use super::connection::LanguageModelConnection;
use crate::server::{
    application_error::ApplicationError, configuration::LanguageModelNetworkAccess,
};

const MAXIMUM_ANSWER_TOKENS: i64 = 16_000;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(180);

pub struct LanguageModelPrompt {
    pub instructions: String,
    pub message: String,
}

#[derive(Debug, Error)]
pub enum LanguageModelError {
    #[error("The language model could not be reached: {0}")]
    Unreachable(String),
    #[error("The language model took too long to answer")]
    TimedOut,
    #[error("The language model rejected the request: {0}")]
    Rejected(String),
    #[error("The language model gave an unusable answer: {0}")]
    UnusableAnswer(String),
    #[error("This server only allows language models on public addresses")]
    PrivateAddressBlocked,
}

impl From<LanguageModelError> for ApplicationError {
    fn from(error: LanguageModelError) -> Self {
        Self::LanguageModelFailed(error.to_string())
    }
}

pub async fn request_structured_answer<Answer: DeserializeOwned + JsonSchema>(
    connection: &LanguageModelConnection,
    network_access: LanguageModelNetworkAccess,
    prompt: LanguageModelPrompt,
) -> Result<Answer, LanguageModelError> {
    match connection {
        LanguageModelConnection::Anthropic {
            api_key,
            model_name,
        } => {
            let client = anthropic::create_client(api_key.as_str())?;
            anthropic::request_answer(&client, model_name.as_str(), prompt).await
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
            openai_compatible::request_answer(endpoint, network_access, prompt).await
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
            openai_compatible::request_answer(endpoint, network_access, prompt).await
        }
    }
}
