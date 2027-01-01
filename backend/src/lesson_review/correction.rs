use serde::Serialize;
use sqlx::PgPool;

use super::{
    lesson_part::{LessonPart, find_parts, join_paragraphs},
    lesson_to_review::LessonToReview,
    mistake::Mistake,
    part_correction::PartCorrection,
    review_outcome::{ReviewOutcome, save_outcome},
    saved_correction::{
        SavedCorrection, delete_correction, find_saved_correction, insert_or_update_correction,
    },
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    learning::{
        inquiry::{InquiryId, lock_explanation, replace_explanation},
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

pub async fn save_corrections(
    database: &PgPool,
    lesson: &LessonToReview,
    mut parts: Vec<LessonPart>,
    corrections: Vec<PartCorrection>,
) -> sqlx::Result<ReviewOutcome> {
    let mut transaction = database.begin().await?;
    let inquiry_id = lesson.inquiry_id;
    let Some(current_explanation) =
        lock_explanation(&mut transaction, lesson.user_id, inquiry_id).await?
    else {
        return Ok(ReviewOutcome::Failed);
    };
    let current_parts = find_parts(&mut transaction, inquiry_id, &current_explanation).await?;
    if current_parts != parts {
        return Ok(ReviewOutcome::Failed);
    }
    let mut saved_correction = find_saved_correction(&mut transaction, inquiry_id)
        .await?
        .unwrap_or(SavedCorrection {
            previous_explanation: Private(current_explanation),
            previous_materials: None,
            mistakes: Private(Vec::new()),
        });
    let mut previous_materials = saved_correction
        .previous_materials
        .take()
        .map_or(Vec::new(), |materials| materials.0);
    let mut has_changed = false;
    for correction in corrections {
        if let (LessonPart::Material(original), LessonPart::Material(corrected)) =
            (correction.original, &correction.corrected)
        {
            if !corrected.save(&mut transaction).await? {
                continue;
            }
            if !previous_materials
                .iter()
                .any(|material| material.is_same_item(&original))
            {
                previous_materials.push(original);
            }
        }
        parts[correction.position] = correction.corrected;
        saved_correction.mistakes.0.extend(correction.mistakes);
        has_changed = true;
    }
    if !has_changed {
        return Ok(ReviewOutcome::Failed);
    }
    saved_correction.previous_materials = Some(Private(previous_materials));
    replace_explanation(&mut transaction, inquiry_id, &join_paragraphs(&parts)).await?;
    save_outcome(&mut *transaction, lesson, ReviewOutcome::Corrected).await?;
    insert_or_update_correction(&mut transaction, inquiry_id, &saved_correction).await?;
    transaction.commit().await?;
    Ok(ReviewOutcome::Corrected)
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
    if lock_explanation(&mut transaction, user_id, inquiry_id)
        .await?
        .is_none()
    {
        return Ok(UndoOutcome::NotFound);
    }
    let Some(correction) = find_saved_correction(&mut transaction, inquiry_id).await? else {
        return Ok(UndoOutcome::NotFound);
    };
    replace_explanation(
        &mut transaction,
        inquiry_id,
        &correction.previous_explanation.0,
    )
    .await?;
    let previous_materials = correction
        .previous_materials
        .map_or(Vec::new(), |materials| materials.0);
    for material in previous_materials {
        material.save(&mut transaction).await?;
    }
    delete_correction(&mut transaction, inquiry_id).await?;
    transaction.commit().await?;
    Ok(UndoOutcome::Undone)
}
