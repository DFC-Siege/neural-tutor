use std::{env::temp_dir, process::Stdio};

use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use tokio::{io::AsyncWriteExt, process::Command, time::timeout};

use super::{LanguageModelError, LanguageModelPrompt, answer_length::AnswerLength};
use crate::language_models::connection::ModelName;

const SEARCH_TOOL: &str = "WebSearch";
const SECRET_VARIABLES: [&str; 2] = ["DATABASE_URL", "SPEECH_API_KEY"];

#[derive(Clone, Copy)]
pub enum ClaudeCodeTools {
    None,
    WebSearch,
}

#[derive(Deserialize)]
struct CommandAnswer {
    is_error: bool,
    #[serde(default)]
    result: String,
    structured_output: Option<Value>,
}

pub async fn request_answer<Answer: DeserializeOwned + JsonSchema>(
    model_name: &ModelName,
    prompt: LanguageModelPrompt,
    tools: ClaudeCodeTools,
    length: AnswerLength,
) -> Result<Answer, LanguageModelError> {
    let mut schema = schema_for!(Answer);
    schema.remove("$schema");
    let mut command = Command::new("claude");
    command
        .args(["--print", "--safe-mode", "--strict-mcp-config"])
        .args(["--no-session-persistence", "--verbose"])
        .args(["--input-format=stream-json", "--output-format=stream-json"])
        .arg("--effort=low")
        .arg(format!("--model={}", model_name.as_str()))
        .arg(format!("--system-prompt={}", prompt.instructions))
        .arg(format!("--json-schema={}", schema.as_value()))
        .args(match tools {
            ClaudeCodeTools::None => vec!["--tools="],
            ClaudeCodeTools::WebSearch => {
                vec!["--tools", SEARCH_TOOL, "--allowedTools", SEARCH_TOOL]
            }
        })
        .current_dir(temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    for variable in SECRET_VARIABLES {
        command.env_remove(variable);
    }
    let output = timeout(
        length.maximum_duration(),
        run_command(command, &describe_message(&prompt)),
    )
    .await
    .map_err(|_| LanguageModelError::TimedOut)?
    .map_err(|error| LanguageModelError::Unreachable(format!("Claude Code: {error}")))?;
    parse_answer(&output)
}

fn describe_message(prompt: &LanguageModelPrompt) -> String {
    let text = json!({ "type": "text", "text": prompt.message });
    let images = prompt.images.iter().map(|image| {
        let source = json!({
            "type": "base64",
            "media_type": image.content_type,
            "data": image.encode(),
        });
        json!({ "type": "image", "source": source })
    });
    let content: Value = images.chain([text]).collect();
    let message = json!({ "type": "user", "message": { "role": "user", "content": content } });
    format!("{message}\n")
}

async fn run_command(mut command: Command, message: &str) -> std::io::Result<Vec<u8>> {
    let mut process = command.spawn()?;
    if let Some(mut input) = process.stdin.take() {
        input.write_all(message.as_bytes()).await?;
    }
    Ok(process.wait_with_output().await?.stdout)
}

fn parse_answer<Answer: DeserializeOwned>(output: &[u8]) -> Result<Answer, LanguageModelError> {
    let unusable = |error: serde_json::Error| LanguageModelError::UnusableAnswer(error.to_string());
    let last_line = output.trim_ascii_end().rsplit(|byte| *byte == b'\n').next();
    let answer: CommandAnswer =
        serde_json::from_slice(last_line.unwrap_or_default()).map_err(unusable)?;
    if answer.is_error {
        return Err(LanguageModelError::Rejected(answer.result));
    }
    let structured_output = answer
        .structured_output
        .ok_or_else(|| LanguageModelError::UnusableAnswer("the answer was empty".to_owned()))?;
    serde_json::from_value(structured_output).map_err(unusable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structured_output_and_errors_are_recognized() {
        let answer = br#"{"is_error":false,"result":"","structured_output":["water"]}"#;
        assert_eq!(parse_answer::<Vec<String>>(answer).unwrap(), ["water"]);
        let failure = br#"{"is_error":true,"result":"Please run /login"}"#;
        assert!(matches!(
            parse_answer::<Vec<String>>(failure),
            Err(LanguageModelError::Rejected(message)) if message.contains("/login")
        ));
    }
}
