use axum::{
    Json, Router,
    extract::{Path, State},
    routing::post,
};
use serde::{Deserialize, Serialize};

use super::{
    grading::{QuizAnswer, QuizResult, grade_quiz},
    quiz::{Quiz, QuizId, QuizQuestion},
    quiz_creation::find_or_create_quiz,
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    knowledge_graph::subject::SubjectId,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

#[derive(Serialize)]
struct QuizForLearner {
    id: QuizId,
    questions: Vec<QuestionForLearner>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum QuestionForLearner {
    MultipleChoice {
        question: String,
        options: Vec<String>,
    },
    Open {
        question: String,
    },
}

#[derive(Deserialize)]
struct AnswersRequest {
    answers: Vec<QuizAnswer>,
}

pub fn assessment_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/subjects/{subject_id}/quizzes", post(start_quiz))
        .route("/quizzes/{quiz_id}/answers", post(submit_answers))
}

async fn start_quiz(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<Json<QuizForLearner>> {
    let quiz = find_or_create_quiz(&state, authenticated_user.user_id, subject_id).await?;
    Ok(Json(quiz.into()))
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

impl From<Quiz> for QuizForLearner {
    fn from(quiz: Quiz) -> Self {
        let questions = quiz
            .questions
            .0
            .into_iter()
            .map(|question| match question {
                QuizQuestion::MultipleChoice {
                    question, options, ..
                } => QuestionForLearner::MultipleChoice { question, options },
                QuizQuestion::Open { question, .. } => QuestionForLearner::Open { question },
            })
            .collect();
        Self {
            id: quiz.id,
            questions,
        }
    }
}
