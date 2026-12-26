use schemars::JsonSchema;
use serde::de::DeserializeOwned;

use super::{
    connection::LanguageModelConnection,
    providers::{LanguageModelPrompt, request_structured_answer},
    saved_connection::find_selected_connection,
};
use crate::{
    accounts::user::UserId,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
        configuration::NetworkAccess,
    },
};

pub struct LanguageModel {
    connection: LanguageModelConnection,
    network_access: NetworkAccess,
}

impl LanguageModel {
    pub async fn of_user(state: &ApplicationState, user_id: UserId) -> ApplicationResult<Self> {
        let encryption_key = &state.configuration.encryption_key;
        let saved_connection = find_selected_connection(&state.database, encryption_key, user_id)
            .await?
            .ok_or(ApplicationError::LanguageModelNotConnected)?;
        Ok(Self {
            connection: saved_connection.connection,
            network_access: state.configuration.language_model_network_access,
        })
    }

    pub async fn request_answer<Answer: DeserializeOwned + JsonSchema>(
        &self,
        prompt: LanguageModelPrompt,
    ) -> ApplicationResult<Answer> {
        Ok(request_structured_answer(&self.connection, self.network_access, prompt).await?)
    }
}
