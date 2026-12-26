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
A learner asks to learn something. Name the one subject they want to know about, like the title of \
an encyclopedia article. Keep it specific and in the language the request is written in, never in the \
language they want to learn. 'I want to learn about black holes' becomes 'Black hole'. 'How do \
vaccines train the immune system?' becomes 'Vaccine'. 'I need some greetings for a trip \
to Spain' becomes 'Spanish greetings'.";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NamedSubject {
    subject_title: String,
}

pub async fn name_requested_subject(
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
    let named_subject: NamedSubject = language_model.request_answer(prompt).await?;
    SubjectTitle::parse(&named_subject.subject_title)
}

fn is_sentence(text: &str) -> bool {
    text.split_whitespace().count() >= MINIMUM_SENTENCE_WORDS
        || text.chars().count() >= MINIMUM_SENTENCE_CHARACTERS
}
