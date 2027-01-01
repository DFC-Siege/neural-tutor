use sqlx::PgConnection;

use super::{lesson_part::LessonMaterial, mistake::Mistake};
use crate::{learning::inquiry::InquiryId, privacy::private::Private};

pub struct SavedCorrection {
    pub previous_explanation: Private<String>,
    pub previous_materials: Option<Private<Vec<LessonMaterial>>>,
    pub mistakes: Private<Vec<Mistake>>,
}

pub async fn find_saved_correction(
    database: &mut PgConnection,
    inquiry_id: InquiryId,
) -> sqlx::Result<Option<SavedCorrection>> {
    sqlx::query_as!(
        SavedCorrection,
        r#"
        SELECT
            previous_explanation AS "previous_explanation: Private<String>",
            previous_materials AS "previous_materials: Private<Vec<LessonMaterial>>",
            corrections AS "mistakes: Private<Vec<Mistake>>"
        FROM lesson_corrections
        WHERE inquiry_id = $1
        "#,
        inquiry_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn insert_or_update_correction(
    database: &mut PgConnection,
    inquiry_id: InquiryId,
    correction: &SavedCorrection,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO lesson_corrections
            (inquiry_id, user_id, previous_explanation, previous_materials, corrections)
        SELECT id, user_id, $2, $3, $4 FROM inquiries WHERE id = $1
        ON CONFLICT (inquiry_id) DO UPDATE
        SET previous_materials = excluded.previous_materials,
            corrections = excluded.corrections,
            is_seen = false,
            created_at = now()
        "#,
        inquiry_id.0,
        &correction.previous_explanation as _,
        &correction.previous_materials as _,
        &correction.mistakes as _,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn delete_correction(
    database: &mut PgConnection,
    inquiry_id: InquiryId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM lesson_corrections WHERE inquiry_id = $1",
        inquiry_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
