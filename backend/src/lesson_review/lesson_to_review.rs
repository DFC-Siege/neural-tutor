use sqlx::PgPool;

use crate::{accounts::user::UserId, learning::inquiry::InquiryId, privacy::private::Private};

const MAXIMUM_ATTEMPTS: i32 = 5;

pub struct LessonToReview {
    pub inquiry_id: InquiryId,
    pub user_id: UserId,
    pub subject_title: String,
    pub question: String,
    pub explanation: String,
}

pub async fn find_unreviewed_lesson(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Option<LessonToReview>> {
    sqlx::query_as!(
        LessonToReview,
        r#"
        SELECT
            inquiries.id AS "inquiry_id: InquiryId",
            inquiries.user_id AS "user_id: UserId",
            subjects.title AS "subject_title: Private<String>",
            inquiries.question AS "question: Private<String>",
            inquiries.explanation AS "explanation: Private<String>"
        FROM inquiries
        JOIN subjects ON subjects.id = inquiries.subject_id
        JOIN language_model_purposes
            ON language_model_purposes.user_id = inquiries.user_id
            AND language_model_purposes.purpose = 'lesson_review'
        LEFT JOIN lesson_reviews ON lesson_reviews.inquiry_id = inquiries.id
        WHERE
            inquiries.user_id = $2
            AND coalesce(language_model_purposes.paused_until < now(), true)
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
        user_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn find_lesson_to_review(
    database: &PgPool,
    user_id: UserId,
    inquiry_id: InquiryId,
) -> sqlx::Result<Option<LessonToReview>> {
    sqlx::query_as!(
        LessonToReview,
        r#"
        SELECT
            inquiries.id AS "inquiry_id: InquiryId",
            inquiries.user_id AS "user_id: UserId",
            subjects.title AS "subject_title: Private<String>",
            inquiries.question AS "question: Private<String>",
            inquiries.explanation AS "explanation: Private<String>"
        FROM inquiries
        JOIN subjects ON subjects.id = inquiries.subject_id
        WHERE inquiries.user_id = $1 AND inquiries.id = $2
        "#,
        user_id.0,
        inquiry_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn find_source_quotes(
    database: &PgPool,
    inquiry_id: InquiryId,
) -> sqlx::Result<Vec<String>> {
    let citations = sqlx::query!(
        r#"
        SELECT number, quote AS "quote: Private<String>"
        FROM citations
        WHERE inquiry_id = $1
        ORDER BY number
        "#,
        inquiry_id.0,
    )
    .fetch_all(database)
    .await?;
    Ok(citations
        .into_iter()
        .map(|citation| format!("[{}] {}", citation.number, citation.quote.0))
        .collect())
}
