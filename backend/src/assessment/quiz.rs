use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    accounts::user::UserId,
    exercises::{answer_checking::ExerciseAnswer, exercise::Exercise},
    knowledge_graph::subject::SubjectId,
    learning::plan::chapter::ChapterId,
    privacy::private::Private,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct QuizId(pub Uuid);

pub type QuizAnswers = Vec<Option<ExerciseAnswer>>;

pub struct Quiz {
    pub id: QuizId,
    pub subject_id: SubjectId,
    pub chapter_id: Option<ChapterId>,
    pub questions: Private<Vec<Exercise>>,
    pub answers: Option<Private<QuizAnswers>>,
}

pub async fn find_unfinished_quiz(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    chapter_id: Option<ChapterId>,
) -> sqlx::Result<Option<Quiz>> {
    sqlx::query_as!(
        Quiz,
        r#"
        SELECT
            id AS "id: QuizId",
            subject_id AS "subject_id: SubjectId",
            chapter_id AS "chapter_id: ChapterId",
            questions AS "questions: Private<Vec<Exercise>>",
            answers AS "answers: Private<QuizAnswers>"
        FROM quizzes
        WHERE user_id = $1 AND subject_id = $2 AND chapter_id IS NOT DISTINCT FROM $3
            AND grades IS NULL
        "#,
        user_id.0,
        subject_id.0,
        chapter_id.map(|id| id.0),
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
            chapter_id AS "chapter_id: ChapterId",
            questions AS "questions: Private<Vec<Exercise>>",
            answers AS "answers: Private<QuizAnswers>"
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
    chapter_id: Option<ChapterId>,
    questions: Vec<Exercise>,
) -> sqlx::Result<Quiz> {
    let quiz = Quiz {
        id: QuizId(Uuid::now_v7()),
        subject_id,
        chapter_id,
        questions: Private(questions),
        answers: None,
    };
    sqlx::query!(
        r#"
        INSERT INTO quizzes (id, user_id, subject_id, chapter_id, questions)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT DO NOTHING
        "#,
        quiz.id.0,
        user_id.0,
        subject_id.0,
        chapter_id.map(|id| id.0),
        &quiz.questions as _,
    )
    .execute(database)
    .await?;
    let unfinished_quiz = find_unfinished_quiz(database, user_id, subject_id, chapter_id).await?;
    Ok(unfinished_quiz.unwrap_or(quiz))
}

pub async fn save_unfinished_answers(
    database: &PgPool,
    user_id: UserId,
    quiz_id: QuizId,
    answers: &QuizAnswers,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE quizzes SET answers = $3 WHERE user_id = $1 AND id = $2 AND grades IS NULL",
        user_id.0,
        quiz_id.0,
        Private(answers) as _,
    )
    .execute(database)
    .await?;
    Ok(())
}
