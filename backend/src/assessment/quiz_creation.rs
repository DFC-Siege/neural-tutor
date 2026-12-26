use super::{
    quiz::{Quiz, find_unfinished_quiz, insert_quiz_or_find_unfinished},
    quiz_draft::{QUIZ_INSTRUCTIONS, QuizDraft},
    reference_tests::gather_example_questions,
};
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
    let example_questions = gather_example_questions(state, user_id, &subject).await?;
    let prompt = LanguageModelPrompt {
        instructions: QUIZ_INSTRUCTIONS.to_owned(),
        message: format!(
            "Subject: {}\n\nPublished example questions:\n{example_questions}\n\
             Study material:\n{study_material}\n\
             Write the test in the same language as this study material.",
            subject.title.as_str()
        ),
    };
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let draft: QuizDraft = language_model.request_answer(prompt).await?;
    let questions = draft.into_questions();
    if questions.is_empty() {
        return Err(ApplicationError::LanguageModelFailed(
            "The language model did not write any usable questions".to_owned(),
        ));
    }
    Ok(insert_quiz_or_find_unfinished(database, user_id, subject_id, questions).await?)
}
