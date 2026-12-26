use std::time::Duration;

use serde_json::json;
use tracing::warn;

use super::voice::choose_voice;
use crate::server::{
    application_error::{ApplicationError, ApplicationResult},
    configuration::{Configuration, NetworkAccess},
    limited_body::read_limited_body,
    public_network::create_http_client,
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const MAXIMUM_AUDIO_BYTES: usize = 20_000_000;
const MAXIMUM_TEXT_CHARACTERS: usize = 800;

pub async fn read_aloud(
    configuration: &Configuration,
    text: &str,
    language_code: &str,
) -> ApplicationResult<Vec<u8>> {
    let text = text.trim();
    if !(1..=MAXIMUM_TEXT_CHARACTERS).contains(&text.chars().count()) {
        return Err(ApplicationError::InvalidInput(
            "Choose a text of 1 to 800 characters to listen to",
        ));
    }
    let (Some(speech_url), Some(voice)) = (
        &configuration.speech_url,
        choose_voice(configuration, language_code),
    ) else {
        return Err(ApplicationError::NotFound);
    };
    let endpoint = format!("{}/audio/speech", speech_url.as_str().trim_end_matches('/'));
    let client = create_http_client(speech_url, NetworkAccess::Unrestricted, REQUEST_TIMEOUT)
        .map_err(|error| fail(&error))?;
    let mut request = client.post(endpoint).json(&json!({
        "model": configuration.speech_model,
        "voice": voice,
        "input": text,
        "response_format": "mp3",
    }));
    if let Some(api_key) = &configuration.speech_api_key {
        request = request.bearer_auth(api_key);
    }
    let response = request
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|error| fail(&error))?;
    read_limited_body(response, MAXIMUM_AUDIO_BYTES)
        .await
        .map_err(|error| fail(&error))
}

fn fail(error: &dyn std::error::Error) -> ApplicationError {
    warn!(%error, "the voice engine did not answer");
    ApplicationError::SpeechFailed
}
