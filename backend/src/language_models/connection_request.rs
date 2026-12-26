use serde::Deserialize;
use url::Url;

use super::connection::{ApiKey, LanguageModelConnection, ModelName};
use crate::server::application_error::{ApplicationError, ApplicationResult};

#[derive(Deserialize)]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum LanguageModelConnectionRequest {
    Anthropic {
        api_key: ApiKeyChange,
        model_name: String,
    },
    OpenAiCompatible {
        base_url: Url,
        api_key: ApiKeyChange,
        model_name: String,
    },
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ApiKeyChange {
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
            } => {
                let previous_api_key = match previous_connection {
                    Some(LanguageModelConnection::Anthropic { api_key, .. }) => Some(api_key),
                    _ => None,
                };
                Ok(LanguageModelConnection::Anthropic {
                    api_key: api_key
                        .apply_to(previous_api_key)?
                        .ok_or(ApplicationError::InvalidInput("Enter an API key"))?,
                    model_name: parse_model_name(&model_name)?,
                })
            }
            Self::OpenAiCompatible {
                base_url,
                api_key,
                model_name,
            } => {
                if !matches!(base_url.scheme(), "http" | "https") {
                    return Err(ApplicationError::InvalidInput(
                        "Use an address that starts with http:// or https://",
                    ));
                }
                let previous_api_key = match previous_connection {
                    Some(LanguageModelConnection::OpenAiCompatible { api_key, .. }) => api_key,
                    _ => None,
                };
                Ok(LanguageModelConnection::OpenAiCompatible {
                    base_url,
                    api_key: api_key.apply_to(previous_api_key)?,
                    model_name: parse_model_name(&model_name)?,
                })
            }
        }
    }
}

impl ApiKeyChange {
    fn apply_to(self, previous_api_key: Option<ApiKey>) -> ApplicationResult<Option<ApiKey>> {
        match self {
            Self::Keep => Ok(previous_api_key),
            Self::Remove => Ok(None),
            Self::Replace { api_key } => ApiKey::parse(&api_key)
                .map(Some)
                .ok_or(ApplicationError::InvalidInput("Enter an API key")),
        }
    }
}

fn parse_model_name(model_name: &str) -> ApplicationResult<ModelName> {
    ModelName::parse(model_name).ok_or(ApplicationError::InvalidInput("Enter a model name"))
}
