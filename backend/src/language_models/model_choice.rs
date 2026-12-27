use serde::{Deserialize, Serialize};

use super::{
    connection::{LanguageModelConnection, LanguageModelConnectionSummary},
    connection_request::LanguageModelConnectionRequest,
};
use crate::{privacy::private::Private, server::application_error::ApplicationResult};

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum ModelChoice {
    Own(LanguageModelConnection),
    Shared(SharedProvider),
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum SharedProvider {
    Shared,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum ModelChoiceRequest {
    Own(LanguageModelConnectionRequest),
    Shared(SharedProvider),
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum ModelChoiceSummary {
    Own(LanguageModelConnectionSummary),
    Shared(SharedProvider),
}

impl ModelChoiceRequest {
    pub fn apply_to(self, previous_choice: Option<ModelChoice>) -> ApplicationResult<ModelChoice> {
        match self {
            Self::Own(request) => {
                let previous_connection = match previous_choice {
                    Some(ModelChoice::Own(connection)) => Some(connection),
                    Some(ModelChoice::Shared(_)) | None => None,
                };
                Ok(ModelChoice::Own(request.apply_to(previous_connection)?))
            }
            Self::Shared(provider) => Ok(ModelChoice::Shared(provider)),
        }
    }
}

impl From<Private<Self>> for ModelChoice {
    fn from(private: Private<Self>) -> Self {
        private.0
    }
}

impl From<ModelChoice> for ModelChoiceSummary {
    fn from(choice: ModelChoice) -> Self {
        match choice {
            ModelChoice::Own(connection) => Self::Own(connection.into()),
            ModelChoice::Shared(provider) => Self::Shared(provider),
        }
    }
}
