use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use url::Url;

use super::{
    connection::LanguageModelConnection,
    model_purpose::{ModelPurpose, find_connection_id_for},
    providers::{
        LanguageModelPrompt, ProviderAccess,
        answer_length::AnswerLength,
        request_structured_answer,
        web_search::{SearchTarget, search_web},
    },
    saved_connection::{SavedConnection, find_connection, find_selected_connection},
};
use crate::{
    accounts::user::UserId,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

const MAXIMUM_FILE_PASSAGES_ON_CLAUDE: usize = 150;
const MAXIMUM_FILE_PASSAGES: usize = 60;
const MAXIMUM_FILE_PASSAGES_ON_OLLAMA: usize = 10;

pub struct LanguageModel {
    connection: LanguageModelConnection,
    access: ProviderAccess,
}

impl LanguageModel {
    pub async fn of_user(state: &ApplicationState, user_id: UserId) -> ApplicationResult<Self> {
        let saved_connection = find_selected_connection(&state.database, user_id)
            .await?
            .ok_or(ApplicationError::LanguageModelNotConnected)?;
        Ok(Self::new(state, saved_connection))
    }

    pub async fn for_purpose(
        state: &ApplicationState,
        user_id: UserId,
        purpose: ModelPurpose,
    ) -> ApplicationResult<Option<Self>> {
        let database = &state.database;
        let Some(connection_id) = find_connection_id_for(database, user_id, purpose).await? else {
            return Ok(None);
        };
        let saved_connection = find_connection(database, user_id, connection_id).await?;
        Ok(saved_connection.map(|saved_connection| Self::new(state, saved_connection)))
    }

    fn new(state: &ApplicationState, saved_connection: SavedConnection) -> Self {
        Self {
            connection: saved_connection.connection,
            access: ProviderAccess::of_server(&state.configuration),
        }
    }

    pub fn maximum_file_passages(&self) -> usize {
        match self.connection {
            LanguageModelConnection::Ollama { .. } => MAXIMUM_FILE_PASSAGES_ON_OLLAMA,
            LanguageModelConnection::OpenAiCompatible { .. } => MAXIMUM_FILE_PASSAGES,
            LanguageModelConnection::Anthropic { .. }
            | LanguageModelConnection::ClaudeCode { .. } => MAXIMUM_FILE_PASSAGES_ON_CLAUDE,
        }
    }

    pub async fn request_answer<Answer: DeserializeOwned + JsonSchema>(
        &self,
        prompt: LanguageModelPrompt,
    ) -> ApplicationResult<Answer> {
        self.request_answer_of(prompt, AnswerLength::Normal).await
    }

    pub async fn request_long_answer<Answer: DeserializeOwned + JsonSchema>(
        &self,
        prompt: LanguageModelPrompt,
    ) -> ApplicationResult<Answer> {
        self.request_answer_of(prompt, AnswerLength::Long).await
    }

    async fn request_answer_of<Answer: DeserializeOwned + JsonSchema>(
        &self,
        prompt: LanguageModelPrompt,
        length: AnswerLength,
    ) -> ApplicationResult<Answer> {
        Ok(request_structured_answer(&self.connection, self.access, prompt, length).await?)
    }

    pub async fn search_web(
        &self,
        request: String,
        target: SearchTarget,
    ) -> ApplicationResult<Vec<Url>> {
        Ok(search_web(&self.connection, self.access, request, target).await?)
    }
}
