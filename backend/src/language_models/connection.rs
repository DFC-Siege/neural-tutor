use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Serialize, Deserialize)]
pub struct ApiKey(String);

#[derive(Serialize, Deserialize)]
pub struct ModelName(String);

#[derive(Serialize, Deserialize)]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum LanguageModelConnection {
    Anthropic {
        api_key: ApiKey,
        model_name: ModelName,
    },
    ClaudeCode {
        model_name: ModelName,
    },
    Ollama {
        base_url: Url,
        model_name: ModelName,
    },
    OpenAiCompatible {
        base_url: Url,
        api_key: Option<ApiKey>,
        model_name: ModelName,
    },
}

#[derive(Serialize)]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum LanguageModelConnectionSummary {
    Anthropic {
        model_name: ModelName,
    },
    ClaudeCode {
        model_name: ModelName,
    },
    Ollama {
        base_url: Url,
        model_name: ModelName,
    },
    OpenAiCompatible {
        base_url: Url,
        model_name: ModelName,
        api_key_status: ApiKeyStatus,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiKeyStatus {
    Saved,
    Absent,
}

impl ApiKey {
    pub fn parse(api_key: &str) -> Option<Self> {
        let api_key = api_key.trim();
        (!api_key.is_empty()).then(|| Self(api_key.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ModelName {
    pub fn parse(model_name: &str) -> Option<Self> {
        let model_name = model_name.trim();
        (!model_name.is_empty()).then(|| Self(model_name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl LanguageModelConnection {
    pub fn into_model_name(self) -> ModelName {
        match self {
            Self::Anthropic { model_name, .. }
            | Self::ClaudeCode { model_name }
            | Self::Ollama { model_name, .. }
            | Self::OpenAiCompatible { model_name, .. } => model_name,
        }
    }
}

impl From<LanguageModelConnection> for LanguageModelConnectionSummary {
    fn from(connection: LanguageModelConnection) -> Self {
        match connection {
            LanguageModelConnection::Anthropic { model_name, .. } => Self::Anthropic { model_name },
            LanguageModelConnection::ClaudeCode { model_name } => Self::ClaudeCode { model_name },
            LanguageModelConnection::Ollama {
                base_url,
                model_name,
            } => Self::Ollama {
                base_url,
                model_name,
            },
            LanguageModelConnection::OpenAiCompatible {
                base_url,
                api_key,
                model_name,
            } => Self::OpenAiCompatible {
                base_url,
                model_name,
                api_key_status: match api_key {
                    Some(_) => ApiKeyStatus::Saved,
                    None => ApiKeyStatus::Absent,
                },
            },
        }
    }
}
