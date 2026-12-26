use anyhow::Context;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use url::Url;

use crate::{accounts::user::UserId, server::encryption::EncryptionKey};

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

impl From<LanguageModelConnection> for LanguageModelConnectionSummary {
    fn from(connection: LanguageModelConnection) -> Self {
        match connection {
            LanguageModelConnection::Anthropic { model_name, .. } => Self::Anthropic { model_name },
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

pub async fn save_language_model_connection(
    database: &PgPool,
    encryption_key: &EncryptionKey,
    user_id: UserId,
    connection: &LanguageModelConnection,
) -> anyhow::Result<()> {
    let serialized_connection = serde_json::to_vec(connection)?;
    let encrypted_connection =
        encryption_key.encrypt(&serialized_connection, user_id.0.as_bytes())?;
    sqlx::query!(
        r#"
        INSERT INTO language_model_connections (user_id, encrypted_connection)
        VALUES ($1, $2)
        ON CONFLICT (user_id) DO UPDATE SET encrypted_connection = excluded.encrypted_connection
        "#,
        user_id.0,
        encrypted_connection,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn find_language_model_connection(
    database: &PgPool,
    encryption_key: &EncryptionKey,
    user_id: UserId,
) -> anyhow::Result<Option<LanguageModelConnection>> {
    let encrypted_connection = sqlx::query_scalar!(
        "SELECT encrypted_connection FROM language_model_connections WHERE user_id = $1",
        user_id.0,
    )
    .fetch_optional(database)
    .await?;

    encrypted_connection
        .map(|encrypted| {
            let serialized_connection = encryption_key.decrypt(&encrypted, user_id.0.as_bytes())?;
            serde_json::from_slice(&serialized_connection)
                .context("the stored language model connection is invalid")
        })
        .transpose()
}
