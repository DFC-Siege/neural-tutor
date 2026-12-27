use axum::{
    Json, Router,
    extract::{Path, State},
    routing::post,
};
use serde::{Deserialize, Serialize};

use super::{
    grading::{QuizResult, grade_quiz},
    quiz::QuizId,
    quiz_creation::find_or_create_quiz,
    reference_tests::{ReferenceTest, find_reference_tests},
};
use crate::{
    accounts::{authenticated_user::AuthenticatedUser, user::UserId},
    exercises::{answer_checking::ExerciseAnswer, exercise::ExerciseForLearner},
    knowledge_graph::subject::SubjectId,
    learning::plan::chapter::ChapterId,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

#[derive(Serialize)]
struct QuizForLearner {
    id: QuizId,
    questions: Vec<ExerciseForLearner>,
    reference_tests: Vec<ReferenceTest>,
}

#[derive(Deserialize)]
struct AnswersRequest {
    answers: Vec<ExerciseAnswer>,
}

pub fn assessment_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/subjects/{subject_id}/quizzes", post(start_quiz))
        .route(
            "/subjects/{subject_id}/chapters/{chapter_id}/quizzes",
            post(start_chapter_quiz),
        )
        .route("/quizzes/{quiz_id}/answers", post(submit_answers))
}

async fn start_quiz(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<Json<QuizForLearner>> {
    let user_id = authenticated_user.user_id;
    prepare_quiz(&state, user_id, subject_id, None).await
}

async fn start_chapter_quiz(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path((subject_id, chapter_id)): Path<(SubjectId, ChapterId)>,
) -> ApplicationResult<Json<QuizForLearner>> {
    let user_id = authenticated_user.user_id;
    prepare_quiz(&state, user_id, subject_id, Some(chapter_id)).await
}

async fn prepare_quiz(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
    chapter_id: Option<ChapterId>,
) -> ApplicationResult<Json<QuizForLearner>> {
    let quiz = find_or_create_quiz(state, user_id, subject_id, chapter_id).await?;
    let questions = quiz.questions.0.into_iter();
    Ok(Json(QuizForLearner {
        id: quiz.id,
        questions: questions.map(ExerciseForLearner::from).collect(),
        reference_tests: find_reference_tests(&state.database, user_id, subject_id).await?,
    }))
}

async fn submit_answers(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(quiz_id): Path<QuizId>,
    Json(request): Json<AnswersRequest>,
) -> ApplicationResult<Json<QuizResult>> {
    let user_id = authenticated_user.user_id;
    let result = grade_quiz(&state, user_id, quiz_id, &request.answers).await?;
    Ok(Json(result))
}
