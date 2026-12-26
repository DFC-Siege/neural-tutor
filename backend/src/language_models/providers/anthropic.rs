use anthropic::{
    CallError, Client,
    types::messages::{MessageCreateParams, MessageParam},
};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;

use super::{LanguageModelError, LanguageModelPrompt, MAXIMUM_ANSWER_TOKENS, REQUEST_TIMEOUT};

pub fn create_client(api_key: &str) -> Result<Client, LanguageModelError> {
    Client::builder()
        .api_key(api_key)
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(|error| LanguageModelError::Rejected(error.to_string()))
}

pub async fn request_answer<Answer: DeserializeOwned + JsonSchema>(
    client: &Client,
    model_name: &str,
    prompt: LanguageModelPrompt,
) -> Result<Answer, LanguageModelError> {
    let parameters = MessageCreateParams::new(
        model_name,
        [MessageParam::user(prompt.message)],
        MAXIMUM_ANSWER_TOKENS,
    )
    .system(prompt.instructions);

    let reply = client.messages().parse::<Answer>(parameters).await?;
    reply
        .parsed_output
        .map_err(|error| LanguageModelError::UnusableAnswer(error.to_string()))
}

impl From<CallError> for LanguageModelError {
    fn from(error: CallError) -> Self {
        match error {
            CallError::Timeout(_) | CallError::Connection(_) => {
                Self::Unreachable(error.to_string())
            }
            CallError::Decode(_) => Self::UnusableAnswer(error.to_string()),
            _ => Self::Rejected(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use anthropic::{transport::mock::MockHttpClient, types::messages::Message};
    use serde::Deserialize;

    use super::*;

    #[derive(Deserialize, JsonSchema)]
    #[serde(deny_unknown_fields)]
    struct Capital {
        name: String,
    }

    fn example_prompt() -> LanguageModelPrompt {
        LanguageModelPrompt {
            instructions: "Be brief".to_owned(),
            message: "What is the capital of France?".to_owned(),
        }
    }

    #[tokio::test]
    async fn structured_answer_is_parsed() {
        let api = MockHttpClient::new();
        api.push_message(Message::mock(r#"{"name":"Paris"}"#));
        let capital: Capital = request_answer(&api.client(), "test-model", example_prompt())
            .await
            .unwrap();
        assert_eq!(capital.name, "Paris");
    }

    #[tokio::test]
    async fn answer_in_the_wrong_format_is_unusable() {
        let api = MockHttpClient::new();
        api.push_message(Message::mock("Paris"));
        let result = request_answer::<Capital>(&api.client(), "test-model", example_prompt()).await;
        assert!(matches!(result, Err(LanguageModelError::UnusableAnswer(_))));
    }
}
