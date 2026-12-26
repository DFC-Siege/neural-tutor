use schemars::JsonSchema;
use serde::Deserialize;

use super::lesson::LessonKind;
use crate::{
    knowledge_graph::subject::SubjectTitle,
    language_models::{language_model::LanguageModel, providers::LanguageModelPrompt},
    server::application_error::ApplicationResult,
};

const MINIMUM_SENTENCE_WORDS: usize = 4;
const MINIMUM_SENTENCE_CHARACTERS: usize = 40;

const REQUEST_INSTRUCTIONS: &str = "\
A learner asks to learn something.

subject_title: Name the one subject the learner wants to know about, like the title of an \
encyclopedia article. Keep it specific and in the language of the learner. 'I want to learn about \
black holes' becomes 'Black hole'. 'How do vaccines train the immune system?' becomes 'Vaccine'. \
'I need some greetings for a trip to Spain' becomes 'Spanish greetings'.

teaches_human_language: true when the learner wants to speak, read or write a language, such as \
'Spanish greetings', 'Japanese' or 'German verbs'. false for everything else, such as 'Black hole', \
'History of Spain' or the programming language 'Python'.";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct InterpretedRequest {
    subject_title: String,
    teaches_human_language: bool,
}

pub struct RequestedSubject {
    pub title: SubjectTitle,
    pub lesson_kind: LessonKind,
}

pub async fn interpret_request(
    language_model: &LanguageModel,
    request: &SubjectTitle,
) -> ApplicationResult<RequestedSubject> {
    let prompt = LanguageModelPrompt {
        instructions: REQUEST_INSTRUCTIONS.to_owned(),
        message: request.as_str().to_owned(),
    };
    let interpretation: InterpretedRequest = language_model.request_answer(prompt).await?;
    let title = match is_sentence(request.as_str()) {
        true => SubjectTitle::parse(&interpretation.subject_title)?,
        false => request.clone(),
    };
    let lesson_kind = match interpretation.teaches_human_language {
        true => LessonKind::HumanLanguage,
        false => LessonKind::Explanation,
    };
    Ok(RequestedSubject { title, lesson_kind })
}

fn is_sentence(text: &str) -> bool {
    text.split_whitespace().count() >= MINIMUM_SENTENCE_WORDS
        || text.chars().count() >= MINIMUM_SENTENCE_CHARACTERS
}
