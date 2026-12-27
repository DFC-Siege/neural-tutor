use serde::Serialize;
use sqlx::PgPool;

use super::{
    mistake::Mistake,
    review_outcome::{ReviewOutcome, save_outcome},
    unreviewed_lesson::UnreviewedLesson,
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    learning::{
        inquiry::{InquiryId, replace_explanation},
        plan::chapter::ChapterId,
    },
    privacy::private::Private,
};

#[derive(Serialize)]
pub struct LessonCorrection {
    inquiry_id: InquiryId,
    chapter_id: Option<ChapterId>,
    subject_id: SubjectId,
    subject_title: String,
    question: String,
    corrected_mistakes: Private<Vec<Mistake>>,
    is_seen: bool,
}

pub enum UndoOutcome {
    Undone,
    NotFound,
}

pub async fn save_correction(
    database: &PgPool,
    lesson: &UnreviewedLesson,
    corrected_text: &str,
    corrected_mistakes: Vec<Mistake>,
) -> sqlx::Result<()> {
    let mut transaction = database.begin().await?;
    save_outcome(&mut *transaction, lesson, ReviewOutcome::Corrected).await?;
    sqlx::query!(
        r#"
        INSERT INTO lesson_corrections (inquiry_id, user_id, previous_explanation, corrections)
        SELECT id, user_id, explanation, $2 FROM inquiries WHERE id = $1
        "#,
        lesson.inquiry_id.0,
        Private(corrected_mistakes) as _,
    )
    .execute(&mut *transaction)
    .await?;
    replace_explanation(&mut transaction, lesson.inquiry_id, corrected_text).await?;
    transaction.commit().await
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
            subjects.title AS "subject_title: Private<String>",
            inquiries.question AS "question: Private<String>",
            lesson_corrections.corrections AS "corrected_mistakes: Private<Vec<Mistake>>",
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
    let mut transaction = database.begin().await?;
    let previous_explanation = sqlx::query_scalar!(
        r#"
        DELETE FROM lesson_corrections
        WHERE user_id = $1 AND inquiry_id = $2
        RETURNING previous_explanation AS "previous_explanation: Private<String>"
        "#,
        user_id.0,
        inquiry_id.0,
    )
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(previous_explanation) = previous_explanation else {
        return Ok(UndoOutcome::NotFound);
    };
    replace_explanation(&mut transaction, inquiry_id, &previous_explanation.0).await?;
    transaction.commit().await?;
    Ok(UndoOutcome::Undone)
}
