use sqlx::PgPool;

use crate::{accounts::user::UserId, learning::inquiry::InquiryId};

const MAXIMUM_ATTEMPTS: i32 = 5;

pub struct UnreviewedLesson {
    pub inquiry_id: InquiryId,
    pub user_id: UserId,
    pub subject_title: String,
    pub question: String,
    pub explanation: String,
    pub source_quotes: Vec<String>,
}

pub async fn find_unreviewed_lesson(database: &PgPool) -> sqlx::Result<Option<UnreviewedLesson>> {
    sqlx::query_as!(
        UnreviewedLesson,
        r#"
        SELECT
            inquiries.id AS "inquiry_id: InquiryId",
            inquiries.user_id AS "user_id: UserId",
            subjects.title AS subject_title,
            inquiries.question,
            inquiries.explanation,
            ARRAY(
                SELECT format('[%s] %s', number, quote)
                FROM citations
                WHERE citations.inquiry_id = inquiries.id
                ORDER BY number
            ) AS "source_quotes!"
        FROM inquiries
        JOIN subjects ON subjects.id = inquiries.subject_id
        JOIN language_model_purposes
            ON language_model_purposes.user_id = inquiries.user_id
            AND language_model_purposes.purpose = 'lesson_review'
        LEFT JOIN lesson_reviews ON lesson_reviews.inquiry_id = inquiries.id
        WHERE
            coalesce(language_model_purposes.paused_until < now(), true)
            AND (
                lesson_reviews.inquiry_id IS NULL
                OR (
                    lesson_reviews.outcome = 'failed'
                    AND lesson_reviews.reviewed_at < language_model_purposes.selected_at
                )
                OR (
                    lesson_reviews.outcome = 'failed'
                    AND lesson_reviews.attempt_count < $1
                    AND lesson_reviews.reviewed_at
                        < now() - lesson_reviews.attempt_count ^ 3 * interval '1 hour'
                )
            )
        ORDER BY lesson_reviews.inquiry_id IS NOT NULL, inquiries.created_at DESC
        LIMIT 1
        "#,
        MAXIMUM_ATTEMPTS,
    )
    .fetch_optional(database)
    .await
}
