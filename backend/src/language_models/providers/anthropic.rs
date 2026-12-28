use anthropic::{
    CallError, Client, StreamError,
    types::messages::{
        Base64ImageSource, Base64ImageSourceMediaType, ContentBlock, ContentBlockParam,
        ImageBlockParam, JsonOutputFormat, MessageCreateParams, MessageParam, OutputConfig,
        WebSearchTool20250305, WebSearchToolResultBlockContent,
    },
};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use tokio::time::timeout;

use super::{LanguageModelError, LanguageModelPrompt, answer_length::AnswerLength};

const MAXIMUM_SEARCHES: i64 = 2;

pub fn create_client(api_key: &str, length: AnswerLength) -> Result<Client, LanguageModelError> {
    Client::builder()
        .api_key(api_key)
        .timeout(length.maximum_duration())
        .build()
        .map_err(|error| LanguageModelError::Rejected(error.to_string()))
}

fn describe_message(prompt: &LanguageModelPrompt) -> Vec<ContentBlockParam> {
    let images = prompt.images.iter().map(|image| {
        let source = Base64ImageSource::builder()
            .data(image.encode())
            .media_type(describe_media_type(image.content_type))
            .build();
        ImageBlockParam::new(source).into()
    });
    images.chain([prompt.message.as_str().into()]).collect()
}

fn describe_media_type(content_type: &str) -> Base64ImageSourceMediaType {
    match content_type {
        "image/png" => Base64ImageSourceMediaType::Png,
        "image/gif" => Base64ImageSourceMediaType::Gif,
        "image/webp" => Base64ImageSourceMediaType::WebP,
        _ => Base64ImageSourceMediaType::Jpeg,
    }
}

pub async fn request_answer<Answer: DeserializeOwned + JsonSchema>(
    client: &Client,
    model_name: &str,
    prompt: LanguageModelPrompt,
    length: AnswerLength,
) -> Result<Answer, LanguageModelError> {
    let parameters = MessageCreateParams::new(
        model_name,
        [MessageParam::user(describe_message(&prompt))],
        length.maximum_tokens(),
    )
    .system(prompt.instructions)
    .output_config(OutputConfig::new().format(JsonOutputFormat::for_type::<Answer>()));

    let receive_reply = async {
        let stream = client
            .messages()
            .create_stream(parameters)
            .accumulate()
            .await?;
        Ok::<_, LanguageModelError>(stream.final_message().await?)
    };
    timeout(length.maximum_duration(), receive_reply)
        .await
        .map_err(|_| LanguageModelError::TimedOut)??
        .parse_output()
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
        AnswerLength::Normal.maximum_tokens(),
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
            CallError::Api(rejection) => Self::RejectedWithStatus {
                status: rejection.status(),
                message: rejection.to_string(),
            },
            CallError::Timeout(_) => Self::TimedOut,
            CallError::Connection(_) => Self::Unreachable(error.to_string()),
            CallError::Decode(_) => Self::UnusableAnswer(error.to_string()),
            _ => Self::Rejected(error.to_string()),
        }
    }
}

impl From<StreamError> for LanguageModelError {
    fn from(error: StreamError) -> Self {
        match error {
            StreamError::Timeout(_) => Self::TimedOut,
            StreamError::Connection(_) => Self::Unreachable(error.to_string()),
            StreamError::Decode(_) => Self::UnusableAnswer(error.to_string()),
            _ => Self::Rejected(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use anthropic::{transport::mock::MockHttpClient, types::messages::Message};
    use serde::Deserialize;
    use serde_json::json;

    use super::{super::PromptImage, *};
    use crate::server::application_error::ApplicationError;

    #[derive(Deserialize, JsonSchema)]
    #[serde(deny_unknown_fields)]
    struct Capital {
        name: String,
    }

    fn example_prompt() -> LanguageModelPrompt {
        LanguageModelPrompt {
            instructions: "Be brief".to_owned(),
            message: "What is the capital of France?".to_owned(),
            images: Vec::new(),
        }
    }

    #[tokio::test]
    async fn structured_answer_is_parsed() {
        let api = MockHttpClient::new();
        api.push_message_stream(Message::mock(r#"{"name":"Paris"}"#));
        let capital: Capital = request_answer(
            &api.client(),
            "test-model",
            example_prompt(),
            AnswerLength::Normal,
        )
        .await
        .unwrap();
        assert_eq!(capital.name, "Paris");
    }

    #[tokio::test]
    async fn only_long_answers_get_more_room() {
        for (length, maximum_tokens) in
            [(AnswerLength::Normal, 16_000), (AnswerLength::Long, 32_000)]
        {
            let api = MockHttpClient::new();
            api.push_message_stream(Message::mock(r#"{"name":"Paris"}"#));
            request_answer::<Capital>(&api.client(), "test-model", example_prompt(), length)
                .await
                .unwrap();
            let request = api.last_request().json();
            assert_eq!(request["max_tokens"], maximum_tokens);
            assert_eq!(request["stream"], true);
            assert_eq!(request["output_config"]["format"]["type"], "json_schema");
        }
    }

    #[tokio::test]
    async fn images_are_sent_before_the_text() {
        let mut prompt = example_prompt();
        prompt.images = vec![PromptImage {
            content_type: "image/png",
            data: b"pixels".to_vec(),
        }];
        let content = serde_json::to_value(describe_message(&prompt)).unwrap();
        assert_eq!(content[0]["source"]["media_type"], "image/png");
        assert_eq!(content[0]["source"]["data"], "cGl4ZWxz");
        assert_eq!(content[1]["text"], "What is the capital of France?");
    }

    #[tokio::test]
    async fn rejection_is_logged_without_the_message_of_the_provider() {
        for (message, reason) in [
            (
                "Schema is too complex for compilation.",
                "the answer format is too complex",
            ),
            (
                "The compiled grammar is too large, which would cause performance issues.",
                "the answer format is too complex",
            ),
            ("A private question", "no known reason"),
        ] {
            let api = MockHttpClient::new();
            let body = json!({
                "type": "error",
                "error": { "type": "invalid_request_error", "message": message },
            });
            api.push_json(400, body.to_string());
            let result = request_answer::<Capital>(
                &api.client(),
                "test-model",
                example_prompt(),
                AnswerLength::Normal,
            )
            .await;
            let error = ApplicationError::from(result.err().unwrap());
            assert!(error.to_string().contains(message));
            assert_eq!(
                error.describe_for_log(),
                format!("the language model rejected the request: 400 Bad Request, {reason}"),
            );
        }
    }

    #[tokio::test]
    async fn answer_in_the_wrong_format_is_unusable() {
        let api = MockHttpClient::new();
        api.push_message_stream(Message::mock("Paris"));
        let result = request_answer::<Capital>(
            &api.client(),
            "test-model",
            example_prompt(),
            AnswerLength::Normal,
        )
        .await;
        assert!(matches!(result, Err(LanguageModelError::UnusableAnswer(_))));
    }
}
