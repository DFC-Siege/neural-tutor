use serde::Deserialize;
use url::Url;

use super::connection::{ApiKey, LanguageModelConnection, ModelName};
use crate::server::application_error::{ApplicationError, ApplicationResult};

const API_KEY_REQUIRED: ApplicationError = ApplicationError::InvalidInput("Enter an API key");

#[derive(Deserialize)]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum LanguageModelConnectionRequest {
    Anthropic {
        api_key: RequiredApiKeyChange,
        model_name: String,
    },
    ClaudeCode {
        model_name: String,
    },
    Ollama {
        base_url: Url,
        model_name: String,
    },
    OpenAiCompatible {
        base_url: Url,
        api_key: OptionalApiKeyChange,
        model_name: String,
    },
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum RequiredApiKeyChange {
    Keep,
    Replace { api_key: String },
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum OptionalApiKeyChange {
    Keep,
    Replace { api_key: String },
    Remove,
}

impl LanguageModelConnectionRequest {
    pub fn apply_to(
        self,
        previous_connection: Option<LanguageModelConnection>,
    ) -> ApplicationResult<LanguageModelConnection> {
        match self {
            Self::Anthropic {
                api_key,
                model_name,
            } => Ok(LanguageModelConnection::Anthropic {
                api_key: match api_key {
                    RequiredApiKeyChange::Keep => find_anthropic_api_key(previous_connection)?,
                    RequiredApiKeyChange::Replace { api_key } => parse_api_key(&api_key)?,
                },
                model_name: parse_model_name(&model_name)?,
            }),
            Self::ClaudeCode { model_name } => Ok(LanguageModelConnection::ClaudeCode {
                model_name: parse_model_name(&model_name)?,
            }),
            Self::Ollama {
                base_url,
                model_name,
            } => Ok(LanguageModelConnection::Ollama {
                base_url: require_web_address(base_url)?,
                model_name: parse_model_name(&model_name)?,
            }),
            Self::OpenAiCompatible {
                base_url,
                api_key,
                model_name,
            } => {
                let base_url = require_web_address(base_url)?;
                Ok(LanguageModelConnection::OpenAiCompatible {
                    api_key: match api_key {
                        OptionalApiKeyChange::Keep => {
                            Some(find_api_key_for_address(previous_connection, &base_url)?)
                        }
                        OptionalApiKeyChange::Replace { api_key } => Some(parse_api_key(&api_key)?),
                        OptionalApiKeyChange::Remove => None,
                    },
                    base_url,
                    model_name: parse_model_name(&model_name)?,
                })
            }
        }
    }
}

fn find_anthropic_api_key(
    previous_connection: Option<LanguageModelConnection>,
) -> ApplicationResult<ApiKey> {
    match previous_connection {
        Some(LanguageModelConnection::Anthropic { api_key, .. }) => Ok(api_key),
        _ => Err(API_KEY_REQUIRED),
    }
}

fn find_api_key_for_address(
    previous_connection: Option<LanguageModelConnection>,
    requested_base_url: &Url,
) -> ApplicationResult<ApiKey> {
    match previous_connection {
        Some(LanguageModelConnection::OpenAiCompatible {
            base_url,
            api_key: Some(api_key),
            ..
        }) if base_url.origin() == requested_base_url.origin() => Ok(api_key),
        _ => Err(API_KEY_REQUIRED),
    }
}

fn require_web_address(base_url: Url) -> ApplicationResult<Url> {
    match base_url.scheme() {
        "http" | "https" => Ok(base_url),
        _ => Err(ApplicationError::InvalidInput(
            "Use an address that starts with http:// or https://",
        )),
    }
}

fn parse_api_key(api_key: &str) -> ApplicationResult<ApiKey> {
    ApiKey::parse(api_key).ok_or(API_KEY_REQUIRED)
}

fn parse_model_name(model_name: &str) -> ApplicationResult<ModelName> {
    ModelName::parse(model_name).ok_or(ApplicationError::InvalidInput("Enter a model name"))
}
