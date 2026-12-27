use serde::{Deserialize, Serialize};

use super::{
    connection::{LanguageModelConnection, LanguageModelConnectionSummary},
    connection_request::LanguageModelConnectionRequest,
    display_name::{DisplayName, parse_display_name},
    shared_model::SharedModelId,
};
use crate::{privacy::private::Private, server::application_error::ApplicationResult};

#[derive(Serialize, Deserialize)]
pub struct NamedModel {
    pub name: Option<DisplayName>,
    #[serde(flatten)]
    pub choice: ModelChoice,
}

#[derive(Deserialize)]
pub struct NamedModelRequest {
    name: Option<String>,
    #[serde(flatten)]
    choice: ModelChoiceRequest,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum ModelChoice {
    Own(LanguageModelConnection),
    Shared(SharedProvider),
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum SharedProvider {
    Shared { shared_model_id: SharedModelId },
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

impl NamedModelRequest {
    pub fn apply_to(self, previous_model: Option<NamedModel>) -> ApplicationResult<NamedModel> {
        Ok(NamedModel {
            name: parse_display_name(self.name)?,
            choice: self
                .choice
                .apply_to(previous_model.map(|model| model.choice))?,
        })
    }
}

impl ModelChoiceRequest {
    fn apply_to(self, previous_choice: Option<ModelChoice>) -> ApplicationResult<ModelChoice> {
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

impl From<Private<Self>> for NamedModel {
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
