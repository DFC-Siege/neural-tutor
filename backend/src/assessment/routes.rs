use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::Deserialize;

use super::{
    grading::{QuizResult, grade_quiz},
    quiz::{QuizAnswers, QuizId, find_quiz, save_unfinished_answers},
    quiz_creation::find_or_create_quiz,
    quiz_overview::{QuizForLearner, QuizOverview, load_quiz_overview},
    reference_tests::find_reference_tests,
};
use crate::{
    accounts::{authenticated_user::AuthenticatedUser, user::UserId},
    exercises::answer_checking::ExerciseAnswer,
    knowledge_graph::subject::SubjectId,
    learning::plan::chapter::ChapterId,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Deserialize)]
struct AnswersRequest {
    answers: Vec<ExerciseAnswer>,
}

#[derive(Deserialize)]
struct UnfinishedAnswersRequest {
    answers: QuizAnswers,
}

pub fn assessment_routes() -> Router<ApplicationState> {
    Router::new()
        .route(
            "/subjects/{subject_id}/quizzes",
            get(show_quizzes).post(start_quiz),
        )
        .route(
            "/subjects/{subject_id}/chapters/{chapter_id}/quizzes",
            get(show_chapter_quizzes).post(start_chapter_quiz),
        )
        .route(
            "/quizzes/{quiz_id}/answers",
            post(submit_answers).put(save_answers),
        )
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
    let reference_tests = find_reference_tests(&state.database, user_id, subject_id).await?;
    Ok(Json(QuizForLearner::new(quiz, reference_tests)))
}

async fn show_quizzes(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<Json<QuizOverview>> {
    let user_id = authenticated_user.user_id;
    let overview = load_quiz_overview(&state.database, user_id, subject_id, None).await?;
    Ok(Json(overview))
}

async fn show_chapter_quizzes(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path((subject_id, chapter_id)): Path<(SubjectId, ChapterId)>,
) -> ApplicationResult<Json<QuizOverview>> {
    let user_id = authenticated_user.user_id;
    let chapter_id = Some(chapter_id);
    let overview = load_quiz_overview(&state.database, user_id, subject_id, chapter_id).await?;
    Ok(Json(overview))
}

async fn save_answers(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(quiz_id): Path<QuizId>,
    Json(request): Json<UnfinishedAnswersRequest>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    let quiz = find_quiz(&state.database, user_id, quiz_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    if request.answers.len() != quiz.questions.0.len() {
        return Err(ApplicationError::InvalidInput("Answer every question"));
    }
    save_unfinished_answers(&state.database, user_id, quiz_id, &request.answers).await?;
    Ok(StatusCode::NO_CONTENT)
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
