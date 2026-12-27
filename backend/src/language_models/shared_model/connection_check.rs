use schemars::JsonSchema;
use serde::Deserialize;

use crate::{
    language_models::{
        connection::LanguageModelConnection,
        providers::{
            LanguageModelPrompt, ProviderAccess, answer_length::AnswerLength,
            request_structured_answer,
        },
    },
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

const CHECK_INSTRUCTIONS: &str = "This checks the connection. Set is_ready to true.";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ConnectionCheck {
    #[serde(rename = "is_ready")]
    _is_ready: bool,
}

pub async fn check_connection(
    state: &ApplicationState,
    connection: &LanguageModelConnection,
) -> ApplicationResult<()> {
    let prompt = LanguageModelPrompt {
        instructions: CHECK_INSTRUCTIONS.to_owned(),
        message: "Are you ready?".to_owned(),
        images: Vec::new(),
    };
    let access = ProviderAccess::of_server(&state.configuration);
    let _: ConnectionCheck =
        request_structured_answer(connection, access, prompt, AnswerLength::Normal).await?;
    Ok(())
}
