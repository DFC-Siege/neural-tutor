use anthropic::{
    CallError, Client,
    types::messages::{
        ContentBlock, MessageCreateParams, MessageParam, WebSearchTool20250305,
        WebSearchToolResultBlockContent,
    },
};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;

use super::{LanguageModelError, LanguageModelPrompt, MAXIMUM_ANSWER_TOKENS, REQUEST_TIMEOUT};

const MAXIMUM_SEARCHES: i64 = 2;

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

pub async fn search_web(
    client: &Client,
    model_name: &str,
    prompt: LanguageModelPrompt,
) -> Result<Vec<String>, LanguageModelError> {
    let parameters = MessageCreateParams::new(
        model_name,
        [MessageParam::user(prompt.message)],
        MAXIMUM_ANSWER_TOKENS,
    )
    .system(prompt.instructions)
    .add_tool(WebSearchTool20250305::new().max_uses(MAXIMUM_SEARCHES));

    let reply = client.messages().create(&parameters).await?;
    let answer = reply.text();
    let found_urls: Vec<String> = reply
        .content
        .into_iter()
        .filter_map(|block| match block {
            ContentBlock::WebSearchToolResult(result) => Some(result.content),
            _ => None,
        })
        .filter_map(|content| match content {
            WebSearchToolResultBlockContent::Results(results) => Some(results),
            _ => None,
        })
        .flatten()
        .map(|result| result.url)
        .collect();
    let (chosen_urls, other_urls): (Vec<_>, Vec<_>) = found_urls
        .into_iter()
        .partition(|url| answer.contains(url.as_str()));
    Ok(match chosen_urls.is_empty() {
        true => other_urls,
        false => chosen_urls,
    })
}

impl From<CallError> for LanguageModelError {
    fn from(error: CallError) -> Self {
        match error {
            CallError::Timeout(_) => Self::TimedOut,
            CallError::Connection(_) => Self::Unreachable(error.to_string()),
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
