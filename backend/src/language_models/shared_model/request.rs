use serde::Deserialize;

use super::{SharedModel, SharedModelId, task::ModelTask};
use crate::{
    language_models::{
        connection::LanguageModelConnection, connection_request::LanguageModelConnectionRequest,
        display_name::parse_display_name,
    },
    server::application_error::{ApplicationError, ApplicationResult},
};

const MAXIMUM_MONTHLY_REQUESTS: i32 = 1_000_000;

#[derive(Deserialize)]
pub struct SharedModelRequest {
    name: Option<String>,
    connection: LanguageModelConnectionRequest,
    tasks: Vec<ModelTask>,
    monthly_request_limit: i32,
}

impl SharedModelRequest {
    pub fn into_model(
        self,
        id: SharedModelId,
        previous_connection: Option<LanguageModelConnection>,
    ) -> ApplicationResult<SharedModel> {
        let connection = self.connection.apply_to(previous_connection)?;
        match connection {
            LanguageModelConnection::Anthropic { .. }
            | LanguageModelConnection::OpenAiCompatible { .. } => {}
            LanguageModelConnection::ClaudeCode { .. } | LanguageModelConnection::Ollama { .. } => {
                return Err(ApplicationError::InvalidInput(
                    "Choose Anthropic or an OpenAI compatible service",
                ));
            }
        }
        if self.tasks.is_empty() {
            return Err(ApplicationError::InvalidInput(
                "Choose what the model may be used for",
            ));
        }
        Ok(SharedModel {
            id,
            name: parse_display_name(self.name)?,
            connection,
            tasks: self.tasks,
            monthly_request_limit: require_limit(self.monthly_request_limit)?,
        })
    }
}

pub fn require_limit(monthly_request_limit: i32) -> ApplicationResult<i32> {
    match monthly_request_limit {
        1..=MAXIMUM_MONTHLY_REQUESTS => Ok(monthly_request_limit),
        _ => Err(ApplicationError::InvalidInput(
            "Enter a limit between 1 and 1,000,000 requests",
        )),
    }
}
