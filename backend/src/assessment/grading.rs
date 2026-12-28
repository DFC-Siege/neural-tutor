use serde::Serialize;

use super::{
    completed_quiz::{QuizCompletion, complete_quiz},
    mastery::{Mastery, is_passed, update_mastery},
    quiz::{QuizId, find_quiz},
};
use crate::{
    accounts::user::UserId,
    exercises::{
        answer_checking::ExerciseAnswer,
        grading::{Grade, grade_answers},
    },
    learning::plan::chapter::{ChapterState, change_chapter_state},
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Serialize)]
pub struct QuizResult {
    pub grades: Vec<Grade>,
    pub mastery: Option<Mastery>,
}

pub async fn grade_quiz(
    state: &ApplicationState,
    user_id: UserId,
    quiz_id: QuizId,
    answers: &[ExerciseAnswer],
) -> ApplicationResult<QuizResult> {
    let quiz = find_quiz(&state.database, user_id, quiz_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let grades = grade_answers(state, user_id, &quiz.questions.0, answers).await?;

    let mut transaction = state.database.begin().await?;
    if let QuizCompletion::AlreadyCompleted =
        complete_quiz(&mut transaction, user_id, quiz_id, answers, &grades).await?
    {
        return Err(ApplicationError::InvalidInput(
            "This quiz was already completed",
        ));
    }
    let mastery = match quiz.chapter_id {
        Some(chapter_id) => {
            if is_passed(&grades) {
                let state = ChapterState::Understood;
                change_chapter_state(&mut transaction, user_id, chapter_id, state).await?;
            }
            None
        }
        None => Some(update_mastery(&mut transaction, user_id, quiz.subject_id, &grades).await?),
    };
    transaction.commit().await?;
    Ok(QuizResult { grades, mastery })
}
