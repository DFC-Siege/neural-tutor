use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use url::Url;

use super::{LanguageModelError, LanguageModelPrompt, answer_length::AnswerLength};
use crate::{
    language_models::connection::{ApiKey, ModelName},
    server::{
        configuration::NetworkAccess,
        limited_body::{BodyError, read_limited_body},
        public_network::create_http_client,
    },
};

const MAXIMUM_REPORTED_ERROR_CHARACTERS: usize = 300;
const MAXIMUM_ANSWER_BYTES: usize = 5_000_000;

pub struct ChatCompletionEndpoint<'a> {
    pub base_url: &'a Url,
    pub api_key: Option<&'a ApiKey>,
    pub model_name: &'a ModelName,
    pub thinking: Thinking,
}

pub enum Thinking {
    ProviderDefault,
    Disabled,
}

#[derive(Deserialize)]
struct ChatCompletion {
    choices: Vec<ChatCompletionChoice>,
}

#[derive(Deserialize)]
struct ChatCompletionChoice {
    message: ChatCompletionMessage,
}

#[derive(Deserialize)]
struct ChatCompletionMessage {
    content: Option<String>,
}

fn describe_message(prompt: &LanguageModelPrompt) -> Value {
    if prompt.images.is_empty() {
        return json!(prompt.message);
    }
    let text = json!({ "type": "text", "text": prompt.message });
    let images = prompt.images.iter().map(|image| {
        let url = format!("data:{};base64,{}", image.content_type, image.encode());
        json!({ "type": "image_url", "image_url": { "url": url } })
    });
    images.chain([text]).collect()
}

pub async fn request_answer<Answer: DeserializeOwned + JsonSchema>(
    endpoint: ChatCompletionEndpoint<'_>,
    network_access: NetworkAccess,
    prompt: LanguageModelPrompt,
    length: AnswerLength,
) -> Result<Answer, LanguageModelError> {
    let schema = schema_for!(Answer);
    let instructions = format!(
        "{}\n\nAnswer only with JSON that matches this schema:\n{}",
        prompt.instructions,
        schema.as_value(),
    );
    let mut body = json!({
        "model": endpoint.model_name,
        "messages": [
            { "role": "system", "content": instructions },
            { "role": "user", "content": describe_message(&prompt) },
        ],
        "response_format": {
            "type": "json_schema",
            "json_schema": { "name": "answer", "strict": true, "schema": schema },
        },
    });

    if let Thinking::Disabled = endpoint.thinking {
        body["reasoning_effort"] = json!("none");
    }

    let client = create_http_client(endpoint.base_url, network_access, length.maximum_duration())?;
    let url = format!(
        "{}/chat/completions",
        endpoint.base_url.as_str().trim_end_matches('/')
    );
    let mut request = client.post(url).json(&body);
    if let Some(api_key) = endpoint.api_key {
        request = request.bearer_auth(api_key.as_str());
    }

    let response = request.send().await?;
    let status = response.status();
    if !status.is_success() {
        let response_body = read_limited_body(response, MAXIMUM_ANSWER_BYTES).await?;
        let details: String = String::from_utf8_lossy(&response_body)
            .chars()
            .take(MAXIMUM_REPORTED_ERROR_CHARACTERS)
            .collect();
        return Err(LanguageModelError::RejectedWithStatus {
            status,
            message: format!("{status} {details}"),
        });
    }

    let response_body = read_limited_body(response, MAXIMUM_ANSWER_BYTES).await?;
    let completion: ChatCompletion = serde_json::from_slice(&response_body)
        .map_err(|error| LanguageModelError::UnusableAnswer(error.to_string()))?;
    let content = completion
        .choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .ok_or_else(|| LanguageModelError::UnusableAnswer("the answer was empty".to_owned()))?;
    serde_json::from_str(&content)
        .map_err(|error| LanguageModelError::UnusableAnswer(error.to_string()))
}

impl From<BodyError> for LanguageModelError {
    fn from(error: BodyError) -> Self {
        match error {
            BodyError::TooLarge => Self::UnusableAnswer(error.to_string()),
            BodyError::Interrupted(error) => error.into(),
        }
    }
}

impl From<reqwest::Error> for LanguageModelError {
    fn from(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            Self::TimedOut
        } else {
            Self::Unreachable(error.to_string())
        }
    }
}
