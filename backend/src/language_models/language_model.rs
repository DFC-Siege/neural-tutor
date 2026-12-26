use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use url::Url;

use super::{
    connection::LanguageModelConnection,
    providers::{
        LanguageModelPrompt, ProviderAccess, request_structured_answer,
        web_search::{SearchTarget, search_web},
    },
    saved_connection::{SavedConnection, find_connection, find_selected_connection},
    web_search_selection::find_web_search_connection_id,
};
use crate::{
    accounts::user::UserId,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

pub struct LanguageModel {
    connection: LanguageModelConnection,
    access: ProviderAccess,
}

impl LanguageModel {
    pub async fn of_user(state: &ApplicationState, user_id: UserId) -> ApplicationResult<Self> {
        let encryption_key = &state.configuration.encryption_key;
        let saved_connection = find_selected_connection(&state.database, encryption_key, user_id)
            .await?
            .ok_or(ApplicationError::LanguageModelNotConnected)?;
        Ok(Self::new(state, saved_connection))
    }

    pub async fn for_web_search(
        state: &ApplicationState,
        user_id: UserId,
    ) -> ApplicationResult<Option<Self>> {
        let database = &state.database;
        let encryption_key = &state.configuration.encryption_key;
        let Some(connection_id) = find_web_search_connection_id(database, user_id).await? else {
            return Ok(None);
        };
        let saved_connection =
            find_connection(database, encryption_key, user_id, connection_id).await?;
        Ok(saved_connection.map(|saved_connection| Self::new(state, saved_connection)))
    }

    fn new(state: &ApplicationState, saved_connection: SavedConnection) -> Self {
        Self {
            connection: saved_connection.connection,
            access: ProviderAccess::of_server(&state.configuration),
        }
    }

    pub async fn request_answer<Answer: DeserializeOwned + JsonSchema>(
        &self,
        prompt: LanguageModelPrompt,
    ) -> ApplicationResult<Answer> {
        Ok(request_structured_answer(&self.connection, self.access, prompt).await?)
    }

    pub async fn search_web(
        &self,
        request: String,
        target: SearchTarget,
    ) -> ApplicationResult<Vec<Url>> {
        Ok(search_web(&self.connection, self.access, request, target).await?)
    }
}
