use schemars::JsonSchema;
use serde::Deserialize;
use url::Url;

use super::{
    LanguageModelError, LanguageModelPrompt, ProviderAccess,
    answer_length::AnswerLength,
    anthropic,
    claude_code::{self, ClaudeCodeTools},
    request_structured_answer,
};
use crate::language_models::connection::LanguageModelConnection;

const PAGE_INSTRUCTIONS: &str = "\
Search the web and choose the pages that serve the request best. Prefer universities, schools, \
museums, public institutions and open textbooks over shops, forums and pages behind a login. Only \
give complete addresses that the search returned, never invent one. Give up to eight web pages from different \
sites, because some cannot be opened, with the best one first. Leave out PDF and Word files.";

const VIDEO_INSTRUCTIONS: &str = "\
Search the web for YouTube videos that explain the topic of this lesson well to someone who is \
learning it. Search for the topic of the lesson itself, not for the wider subject. Prefer teachers, \
universities, museums and channels known for clear explanations, in the language of the lesson, or \
otherwise in English. Only give complete addresses of single videos that the search returned, such \
as https://www.youtube.com/watch?v=..., never invent one, and never a channel or playlist. Give up \
to eight, with the best one first, and none when nothing fits.";

#[derive(Clone, Copy)]
pub enum SearchTarget {
    Pages,
    Videos,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FoundPages {
    urls: Vec<String>,
}

pub async fn search_web(
    connection: &LanguageModelConnection,
    access: ProviderAccess,
    request: String,
    target: SearchTarget,
) -> Result<Vec<Url>, LanguageModelError> {
    let prompt = LanguageModelPrompt {
        instructions: match target {
            SearchTarget::Pages => PAGE_INSTRUCTIONS,
            SearchTarget::Videos => VIDEO_INSTRUCTIONS,
        }
        .to_owned(),
        message: request,
        images: Vec::new(),
    };
    let found_pages: Vec<String> = match connection {
        LanguageModelConnection::Anthropic {
            api_key,
            model_name,
        } => {
            let client = anthropic::create_client(api_key.as_str(), AnswerLength::Normal)?;
            anthropic::search_web(&client, model_name.as_str(), prompt).await?
        }
        LanguageModelConnection::ClaudeCode { model_name } => {
            access.require_claude_code()?;
            let tools = ClaudeCodeTools::WebSearch;
            let answer: FoundPages =
                claude_code::request_answer(model_name, prompt, tools, AnswerLength::Normal)
                    .await?;
            answer.urls
        }
        LanguageModelConnection::Ollama { .. } => {
            return Err(LanguageModelError::Rejected(
                "Ollama cannot search the web".to_owned(),
            ));
        }
        LanguageModelConnection::OpenAiCompatible { .. } => {
            let answer: FoundPages =
                request_structured_answer(connection, access, prompt, AnswerLength::Normal).await?;
            answer.urls
        }
    };
    Ok(found_pages
        .iter()
        .filter_map(|url| Url::parse(url).ok())
        .collect())
}
