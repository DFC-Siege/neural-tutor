use rand::seq::SliceRandom;
use schemars::JsonSchema;
use serde::Deserialize;

use super::quiz::{Quiz, QuizQuestion, find_unfinished_quiz, insert_quiz_or_find_unfinished};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::{SubjectId, find_subject_by_id},
    language_models::{language_model::LanguageModel, providers::LanguageModelPrompt},
    learning::inquiry::find_inquiries_of_subject,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

const QUIZ_INSTRUCTIONS: &str = "\
You write a short quiz that checks whether a learner understands what they studied. Ask only about \
what the study material explains, and prefer questions about reasons over questions about facts.

multiple_choice_questions: Three questions. Each has one correct_option and three wrong_options \
that are plausible but clearly wrong. The explanation says in one or two sentences why the correct \
option is right.

open_questions: One question that asks the learner to explain a reason in their own words, with \
the expected_answer in one or two sentences.

When the study material teaches a human language, ask the learner to translate, complete or build \
sentences instead of asking for reasons.

Write in the language of the study material.";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct QuizDraft {
    multiple_choice_questions: Vec<MultipleChoiceDraft>,
    open_questions: Vec<OpenDraft>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MultipleChoiceDraft {
    question: String,
    correct_option: String,
    wrong_options: Vec<String>,
    explanation: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OpenDraft {
    question: String,
    expected_answer: String,
}

pub async fn find_or_create_quiz(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
) -> ApplicationResult<Quiz> {
    let database = &state.database;
    if let Some(quiz) = find_unfinished_quiz(database, user_id, subject_id).await? {
        return Ok(quiz);
    }
    let subject = find_subject_by_id(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let inquiries = find_inquiries_of_subject(database, user_id, subject_id).await?;
    if inquiries.is_empty() {
        return Err(ApplicationError::InvalidInput(
            "Explore this subject before taking a quiz",
        ));
    }

    let study_material: String = inquiries
        .iter()
        .map(|inquiry| format!("{}\n{}\n\n", inquiry.question, inquiry.explanation))
        .collect();
    let prompt = LanguageModelPrompt {
        instructions: QUIZ_INSTRUCTIONS.to_owned(),
        message: format!(
            "Subject: {}\n\nStudy material:\n{study_material}\n\
             Write the test in the same language as this study material.",
            subject.title.as_str()
        ),
    };
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let questions = create_questions(language_model.request_answer(prompt).await?);
    if questions.is_empty() {
        return Err(ApplicationError::LanguageModelFailed(
            "The language model did not write any usable questions".to_owned(),
        ));
    }
    Ok(insert_quiz_or_find_unfinished(database, user_id, subject_id, questions).await?)
}

fn create_questions(draft: QuizDraft) -> Vec<QuizQuestion> {
    let multiple_choice_questions = draft
        .multiple_choice_questions
        .into_iter()
        .filter_map(create_multiple_choice_question);
    let open_questions = draft
        .open_questions
        .into_iter()
        .map(|draft| QuizQuestion::Open {
            question: draft.question,
            expected_answer: draft.expected_answer,
        });
    multiple_choice_questions.chain(open_questions).collect()
}

fn create_multiple_choice_question(draft: MultipleChoiceDraft) -> Option<QuizQuestion> {
    let mut options = draft.wrong_options;
    options.retain(|option| *option != draft.correct_option);
    if options.is_empty() {
        return None;
    }
    options.push(draft.correct_option.clone());
    options.shuffle(&mut rand::rng());
    let correct_option = options
        .iter()
        .position(|option| *option == draft.correct_option)?;
    Some(QuizQuestion::MultipleChoice {
        question: draft.question,
        options,
        correct_option,
        explanation: draft.explanation,
    })
}
