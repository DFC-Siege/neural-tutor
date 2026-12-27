use serde::Serialize;
use sqlx::{PgConnection, PgPool, types::Json};

use super::{
    mistake::{Mistake, correct_mistakes},
    unreviewed_lesson::UnreviewedLesson,
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    learning::{inquiry::InquiryId, plan::chapter::ChapterId},
};

#[derive(Debug, Clone, Copy, sqlx::Type)]
#[sqlx(type_name = "lesson_review_outcome", rename_all = "snake_case")]
enum ReviewOutcome {
    Failed,
    NoMistakes,
    Corrected,
}

#[derive(Serialize)]
pub struct LessonCorrection {
    inquiry_id: InquiryId,
    chapter_id: Option<ChapterId>,
    subject_id: SubjectId,
    subject_title: String,
    question: String,
    corrected_mistakes: Json<Vec<Mistake>>,
    is_seen: bool,
}

pub enum UndoOutcome {
    Undone,
    NotFound,
}

pub async fn save_review(
    database: &PgPool,
    lesson: &UnreviewedLesson,
    mistakes: Vec<Mistake>,
) -> sqlx::Result<()> {
    let mut transaction = database.begin().await?;
    let correction = correct_mistakes(&lesson.explanation, mistakes);
    if correction.corrected_mistakes.is_empty() {
        insert_review(&mut transaction, lesson, ReviewOutcome::NoMistakes).await?;
        return transaction.commit().await;
    }
    insert_review(&mut transaction, lesson, ReviewOutcome::Corrected).await?;
    sqlx::query!(
        r#"
        INSERT INTO lesson_corrections (inquiry_id, user_id, previous_explanation, corrections)
        SELECT id, user_id, explanation, $2 FROM inquiries WHERE id = $1
        "#,
        lesson.inquiry_id.0,
        Json(correction.corrected_mistakes) as _,
    )
    .execute(&mut *transaction)
    .await?;
    sqlx::query!(
        "UPDATE inquiries SET explanation = $2 WHERE id = $1",
        lesson.inquiry_id.0,
        correction.text,
    )
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await
}

pub async fn save_failed_review(database: &PgPool, lesson: &UnreviewedLesson) -> sqlx::Result<()> {
    let mut connection = database.acquire().await?;
    insert_review(&mut connection, lesson, ReviewOutcome::Failed).await
}

async fn insert_review(
    database: &mut PgConnection,
    lesson: &UnreviewedLesson,
    outcome: ReviewOutcome,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO lesson_reviews (inquiry_id, user_id, outcome)
        SELECT id, user_id, $2 FROM inquiries WHERE id = $1 FOR UPDATE
        ON CONFLICT (inquiry_id) DO UPDATE
        SET
            outcome = excluded.outcome,
            attempt_count = lesson_reviews.attempt_count + 1,
            reviewed_at = now()
        "#,
        lesson.inquiry_id.0,
        outcome as ReviewOutcome,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn find_corrections(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Vec<LessonCorrection>> {
    sqlx::query_as!(
        LessonCorrection,
        r#"
        SELECT
            inquiries.id AS "inquiry_id: InquiryId",
            inquiries.chapter_id AS "chapter_id: ChapterId",
            subjects.id AS "subject_id: SubjectId",
            subjects.title AS subject_title,
            inquiries.question,
            lesson_corrections.corrections AS "corrected_mistakes: Json<Vec<Mistake>>",
            lesson_corrections.is_seen
        FROM lesson_corrections
        JOIN inquiries ON inquiries.id = lesson_corrections.inquiry_id
        JOIN subjects ON subjects.id = inquiries.subject_id
        WHERE lesson_corrections.user_id = $1
        ORDER BY lesson_corrections.created_at DESC
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn mark_correction_seen(
    database: &PgPool,
    user_id: UserId,
    inquiry_id: InquiryId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE lesson_corrections SET is_seen = true WHERE user_id = $1 AND inquiry_id = $2",
        user_id.0,
        inquiry_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn undo_correction(
    database: &PgPool,
    user_id: UserId,
    inquiry_id: InquiryId,
) -> sqlx::Result<UndoOutcome> {
    let result = sqlx::query!(
        r#"
        WITH undone AS (
            DELETE FROM lesson_corrections
            WHERE user_id = $1 AND inquiry_id = $2
            RETURNING inquiry_id, previous_explanation
        )
        UPDATE inquiries
        SET explanation = undone.previous_explanation
        FROM undone
        WHERE inquiries.id = undone.inquiry_id
        "#,
        user_id.0,
        inquiry_id.0,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => UndoOutcome::NotFound,
        _ => UndoOutcome::Undone,
    })
}
