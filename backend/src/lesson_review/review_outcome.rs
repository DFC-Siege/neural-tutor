use sqlx::{PgExecutor, PgPool};

use super::unreviewed_lesson::UnreviewedLesson;

#[derive(Debug, Clone, Copy, sqlx::Type)]
#[sqlx(type_name = "lesson_review_outcome", rename_all = "snake_case")]
pub enum ReviewOutcome {
    Failed,
    NoMistakes,
    Corrected,
}

pub async fn record_failed_attempt(
    database: &PgPool,
    lesson: &UnreviewedLesson,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO lesson_reviews (inquiry_id, user_id, outcome)
        SELECT id, user_id, 'failed' FROM inquiries WHERE id = $1
        ON CONFLICT (inquiry_id) DO UPDATE
        SET attempt_count = lesson_reviews.attempt_count + 1, reviewed_at = now()
        "#,
        lesson.inquiry_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn save_outcome(
    database: impl PgExecutor<'_>,
    lesson: &UnreviewedLesson,
    outcome: ReviewOutcome,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE lesson_reviews SET outcome = $2 WHERE inquiry_id = $1",
        lesson.inquiry_id.0,
        outcome as ReviewOutcome,
    )
    .execute(database)
    .await?;
    Ok(())
}
