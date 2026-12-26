use schemars::JsonSchema;
use serde::Deserialize;

use crate::{
    knowledge_graph::subject::SubjectTitle,
    language_models::{language_model::LanguageModel, providers::LanguageModelPrompt},
    server::application_error::ApplicationResult,
};

const MINIMUM_SENTENCE_WORDS: usize = 4;
const MINIMUM_SENTENCE_CHARACTERS: usize = 40;

const NAMING_INSTRUCTIONS: &str = "\
Name the one subject the learner wants to know about, like the title of an encyclopedia article. \
Keep it specific and in the language of the learner.

'I want to learn about black holes' becomes 'Black hole'. 'How do vaccines train the immune \
system?' becomes 'Vaccine'. 'Basic greetings for a trip to Spain' becomes 'Spanish greetings'.";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NamedSubject {
    subject_title: String,
}

pub async fn name_subject(
    language_model: &LanguageModel,
    request: &SubjectTitle,
) -> ApplicationResult<SubjectTitle> {
    if !is_sentence(request.as_str()) {
        return Ok(request.clone());
    }
    let prompt = LanguageModelPrompt {
        instructions: NAMING_INSTRUCTIONS.to_owned(),
        message: request.as_str().to_owned(),
    };
    let NamedSubject { subject_title } = language_model.request_answer(prompt).await?;
    Ok(SubjectTitle::parse(&subject_title).unwrap_or_else(|_| request.clone()))
}

fn is_sentence(text: &str) -> bool {
    text.split_whitespace().count() >= MINIMUM_SENTENCE_WORDS
        || text.chars().count() >= MINIMUM_SENTENCE_CHARACTERS
}
