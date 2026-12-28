use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;

use super::quiz::{QuizAnswers, QuizId};
use crate::{
    accounts::user::UserId,
    exercises::{answer_checking::ExerciseAnswer, exercise::Exercise, grading::Grade},
    knowledge_graph::subject::SubjectId,
    learning::plan::chapter::ChapterId,
    privacy::private::Private,
};

pub struct CompletedQuiz {
    pub id: QuizId,
    pub completed_at: OffsetDateTime,
    pub questions: Private<Vec<Exercise>>,
    pub answers: Option<Private<QuizAnswers>>,
    pub grades: Private<Vec<Grade>>,
}

pub enum QuizCompletion {
    Completed,
    AlreadyCompleted,
}

pub async fn find_completed_quizzes(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    chapter_id: Option<ChapterId>,
) -> sqlx::Result<Vec<CompletedQuiz>> {
    sqlx::query_as!(
        CompletedQuiz,
        r#"
        SELECT
            id AS "id: QuizId",
            completed_at AS "completed_at!",
            questions AS "questions: Private<Vec<Exercise>>",
            answers AS "answers: Private<QuizAnswers>",
            grades AS "grades!: Private<Vec<Grade>>"
        FROM quizzes
        WHERE user_id = $1 AND subject_id = $2 AND chapter_id IS NOT DISTINCT FROM $3
            AND grades IS NOT NULL
        ORDER BY completed_at DESC
        "#,
        user_id.0,
        subject_id.0,
        chapter_id.map(|id| id.0),
    )
    .fetch_all(database)
    .await
}

pub async fn complete_quiz(
    database: &mut PgConnection,
    user_id: UserId,
    quiz_id: QuizId,
    answers: &[ExerciseAnswer],
    grades: &[Grade],
) -> sqlx::Result<QuizCompletion> {
    let result = sqlx::query!(
        r#"
        UPDATE quizzes
        SET answers = $3, grades = $4, completed_at = now()
        WHERE user_id = $1 AND id = $2 AND grades IS NULL
        "#,
        user_id.0,
        quiz_id.0,
        Private(answers) as _,
        Private(grades) as _,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => QuizCompletion::AlreadyCompleted,
        _ => QuizCompletion::Completed,
    })
}
