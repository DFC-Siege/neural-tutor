use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use tracing::warn;
use url::Url;

use super::{
    connection::LanguageModelConnection,
    model_choice::ModelChoice,
    model_purpose::{ModelPurpose, find_connection_id_for, pause_purpose},
    providers::{
        LanguageModelError, LanguageModelPrompt, ProviderAccess,
        answer_length::AnswerLength,
        request_structured_answer,
        web_search::{SearchTarget, search_web},
    },
    saved_connection::{find_connection, find_selected_connection},
    shared_model::access::{AvailableSharedModel, RequestAllowance, find_available_shared_model},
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
    allowance: RequestAllowance,
}

impl LanguageModel {
    pub async fn of_user(state: &ApplicationState, user_id: UserId) -> ApplicationResult<Self> {
        let saved_connection = find_selected_connection(&state.database, user_id)
            .await?
            .ok_or(ApplicationError::LanguageModelNotConnected)?;
        Self::chosen(state, user_id, saved_connection.model.choice).await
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
        match find_connection(database, user_id, connection_id).await? {
            Some(saved_connection) => Self::chosen(state, user_id, saved_connection.model.choice)
                .await
                .map(Some),
            None => Ok(None),
        }
    }

    pub async fn for_background_work(
        state: &ApplicationState,
        user_id: UserId,
        purpose: ModelPurpose,
    ) -> ApplicationResult<Option<Self>> {
        match Self::for_purpose(state, user_id, purpose).await {
            Ok(Some(language_model))
                if language_model.allowance.has_requests_for_background_work() =>
            {
                Ok(Some(language_model))
            }
            Ok(_) | Err(ApplicationError::SharedModelUnavailable) => {
                pause_purpose(&state.database, user_id, purpose).await?;
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    async fn chosen(
        state: &ApplicationState,
        user_id: UserId,
        choice: ModelChoice,
    ) -> ApplicationResult<Self> {
        match choice {
            ModelChoice::Own(connection) => Ok(Self {
                connection,
                access: ProviderAccess::of_server(&state.configuration),
                allowance: RequestAllowance::Unlimited,
            }),
            ModelChoice::Shared(_) => find_available_shared_model(&state.database, user_id)
                .await?
                .map(|shared_model| Self::shared(state, user_id, shared_model))
                .ok_or(ApplicationError::SharedModelUnavailable),
        }
    }

    fn shared(
        state: &ApplicationState,
        user_id: UserId,
        shared_model: AvailableSharedModel,
    ) -> Self {
        Self {
            connection: shared_model.model.connection,
            access: ProviderAccess::of_server(&state.configuration),
            allowance: RequestAllowance::Monthly {
                database: state.database.clone(),
                user_id,
                limit: shared_model.model.monthly_request_limit,
                used_request_count: shared_model.used_request_count,
            },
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
        self.allowance.spend_request().await?;
        request_structured_answer(&self.connection, self.access, prompt, length)
            .await
            .map_err(|error| self.describe_failure(error))
    }

    pub async fn search_web(
        &self,
        request: String,
        target: SearchTarget,
    ) -> ApplicationResult<Vec<Url>> {
        self.allowance.spend_request().await?;
        search_web(&self.connection, self.access, request, target)
            .await
            .map_err(|error| self.describe_failure(error))
    }

    fn describe_failure(&self, error: LanguageModelError) -> ApplicationError {
        let error = ApplicationError::from(error);
        match self.allowance {
            RequestAllowance::Unlimited => error,
            RequestAllowance::Monthly { .. } => {
                warn!(error = %error.describe_for_log(), "the shared language model failed");
                ApplicationError::SharedModelFailed
            }
        }
    }
}
