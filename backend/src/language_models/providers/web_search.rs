use schemars::JsonSchema;
use serde::Deserialize;
use url::Url;

use super::{
    LanguageModelError, LanguageModelPrompt, ProviderAccess, anthropic,
    claude_code::{self, ClaudeCodeTools},
    request_structured_answer,
};
use crate::language_models::connection::LanguageModelConnection;

const SEARCH_INSTRUCTIONS: &str = "\
Search the web and choose the pages that serve the request best. Prefer universities, schools, \
museums, public institutions and open textbooks over shops, forums and pages behind a login. Only \
give complete addresses that the search returned, never invent one. Give up to eight web pages from different \
sites, because some cannot be opened, with the best one first. Leave out PDF and Word files.";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FoundPages {
    urls: Vec<String>,
}

pub async fn search_web(
    connection: &LanguageModelConnection,
    access: ProviderAccess,
    request: String,
) -> Result<Vec<Url>, LanguageModelError> {
    let prompt = LanguageModelPrompt {
        instructions: SEARCH_INSTRUCTIONS.to_owned(),
        message: request,
    };
    let found_pages: Vec<String> = match connection {
        LanguageModelConnection::Anthropic {
            api_key,
            model_name,
        } => {
            let client = anthropic::create_client(api_key.as_str())?;
            anthropic::search_web(&client, model_name.as_str(), prompt).await?
        }
        LanguageModelConnection::ClaudeCode { model_name } => {
            access.require_claude_code()?;
            let tools = ClaudeCodeTools::WebSearch;
            let answer: FoundPages = claude_code::request_answer(model_name, prompt, tools).await?;
            answer.urls
        }
        LanguageModelConnection::Ollama { .. } => {
            return Err(LanguageModelError::Rejected(
                "Ollama cannot search the web".to_owned(),
            ));
        }
        LanguageModelConnection::OpenAiCompatible { .. } => {
            let answer: FoundPages = request_structured_answer(connection, access, prompt).await?;
            answer.urls
        }
    };
    Ok(found_pages
        .iter()
        .filter_map(|url| Url::parse(url).ok())
        .collect())
}
