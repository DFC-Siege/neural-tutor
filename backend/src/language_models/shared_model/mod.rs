pub mod access;
pub mod connection_check;

use anyhow::Context;
use serde::Deserialize;
use sqlx::{PgPool, types::Json};

use super::{
    connection::LanguageModelConnection,
    connection_request::LanguageModelConnectionRequest,
    display_name::{DisplayName, parse_display_name},
};
use crate::server::application_error::{ApplicationError, ApplicationResult};

const MAXIMUM_MONTHLY_REQUESTS: i32 = 1_000_000;

pub struct SharedModel {
    pub name: Option<DisplayName>,
    pub connection: LanguageModelConnection,
    pub monthly_request_limit: i32,
}

#[derive(Deserialize)]
pub struct SharedModelRequest {
    name: Option<String>,
    connection: LanguageModelConnectionRequest,
    monthly_request_limit: i32,
}

impl SharedModelRequest {
    pub fn apply_to(self, previous_model: Option<SharedModel>) -> ApplicationResult<SharedModel> {
        let connection = self
            .connection
            .apply_to(previous_model.map(|model| model.connection))?;
        match connection {
            LanguageModelConnection::Anthropic { .. }
            | LanguageModelConnection::OpenAiCompatible { .. } => {}
            LanguageModelConnection::ClaudeCode { .. } | LanguageModelConnection::Ollama { .. } => {
                return Err(ApplicationError::InvalidInput(
                    "Choose Anthropic or an OpenAI compatible service",
                ));
            }
        }
        if !(1..=MAXIMUM_MONTHLY_REQUESTS).contains(&self.monthly_request_limit) {
            return Err(ApplicationError::InvalidInput(
                "Enter a limit between 1 and 1,000,000 requests",
            ));
        }
        Ok(SharedModel {
            name: parse_display_name(self.name)?,
            connection,
            monthly_request_limit: self.monthly_request_limit,
        })
    }
}

impl From<Json<Self>> for LanguageModelConnection {
    fn from(json: Json<Self>) -> Self {
        json.0
    }
}

pub async fn find_shared_model(database: &PgPool) -> anyhow::Result<Option<SharedModel>> {
    sqlx::query_as!(
        SharedModel,
        r#"
        SELECT
            name AS "name: DisplayName",
            connection AS "connection: Json<LanguageModelConnection>",
            monthly_request_limit
        FROM shared_language_model
        "#
    )
    .fetch_optional(database)
    .await
    .context("could not load the shared language model")
}

pub async fn save_shared_model(database: &PgPool, model: &SharedModel) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO shared_language_model (connection, monthly_request_limit, name)
        VALUES ($1, $2, $3)
        ON CONFLICT (is_only_row) DO UPDATE
        SET
            connection = excluded.connection,
            monthly_request_limit = excluded.monthly_request_limit,
            name = excluded.name
        "#,
        Json(&model.connection) as _,
        model.monthly_request_limit,
        model.name.as_ref() as _,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn delete_shared_model(database: &PgPool) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM shared_language_model")
        .execute(database)
        .await?;
    Ok(())
}
