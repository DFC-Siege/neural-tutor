use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool, types::Json};
use uuid::Uuid;

use crate::{accounts::user::UserId, knowledge_graph::subject::SubjectId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct QuizId(pub Uuid);

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QuizQuestion {
    MultipleChoice {
        question: String,
        options: Vec<String>,
        correct_option: usize,
        explanation: String,
    },
    Open {
        question: String,
        expected_answer: String,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum QuizState {
    InProgress,
    Completed { grades: Vec<Grade> },
}

#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Grade {
    pub verdict: Verdict,
    pub feedback: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Correct,
    PartlyCorrect,
    Incorrect,
}

pub struct Quiz {
    pub id: QuizId,
    pub subject_id: SubjectId,
    pub questions: Json<Vec<QuizQuestion>>,
}

pub enum QuizCompletion {
    Completed,
    AlreadyCompleted,
}

pub async fn find_unfinished_quiz(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Option<Quiz>> {
    sqlx::query_as!(
        Quiz,
        r#"
        SELECT
            id AS "id: QuizId",
            subject_id AS "subject_id: SubjectId",
            questions AS "questions: Json<Vec<QuizQuestion>>"
        FROM quizzes
        WHERE user_id = $1 AND subject_id = $2 AND state ->> 'status' = 'in_progress'
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn find_quiz(
    database: &PgPool,
    user_id: UserId,
    quiz_id: QuizId,
) -> sqlx::Result<Option<Quiz>> {
    sqlx::query_as!(
        Quiz,
        r#"
        SELECT
            id AS "id: QuizId",
            subject_id AS "subject_id: SubjectId",
            questions AS "questions: Json<Vec<QuizQuestion>>"
        FROM quizzes
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        quiz_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn insert_quiz_or_find_unfinished(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    questions: Vec<QuizQuestion>,
) -> sqlx::Result<Quiz> {
    let quiz = Quiz {
        id: QuizId(Uuid::now_v7()),
        subject_id,
        questions: Json(questions),
    };
    sqlx::query!(
        r#"
        INSERT INTO quizzes (id, user_id, subject_id, questions, state)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT DO NOTHING
        "#,
        quiz.id.0,
        user_id.0,
        subject_id.0,
        &quiz.questions as _,
        Json(QuizState::InProgress) as _,
    )
    .execute(database)
    .await?;
    let unfinished_quiz = find_unfinished_quiz(database, user_id, subject_id).await?;
    Ok(unfinished_quiz.unwrap_or(quiz))
}

pub async fn complete_quiz(
    database: &mut PgConnection,
    user_id: UserId,
    quiz_id: QuizId,
    grades: &[Grade],
) -> sqlx::Result<QuizCompletion> {
    let state = QuizState::Completed {
        grades: grades.to_vec(),
    };
    let result = sqlx::query!(
        r#"
        UPDATE quizzes
        SET state = $3
        WHERE user_id = $1 AND id = $2 AND state ->> 'status' = 'in_progress'
        "#,
        user_id.0,
        quiz_id.0,
        Json(state) as _,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => QuizCompletion::AlreadyCompleted,
        _ => QuizCompletion::Completed,
    })
}
