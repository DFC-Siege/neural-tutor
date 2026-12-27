use sqlx::PgPool;

use super::{
    inquiry::{Inquiry, InquiryDepth, InquiryId},
    plan::chapter::ChapterId,
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    privacy::private::Private,
    server::application_error::{ApplicationError, ApplicationResult},
};

const MAXIMUM_RECENT_QUESTIONS: i64 = 20;

pub async fn find_recent_questions(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<String>> {
    let questions = sqlx::query_scalar!(
        r#"
        SELECT question AS "question: Private<String>"
        FROM inquiries
        WHERE user_id = $1 AND subject_id = $2 AND parent_inquiry_id IS NOT NULL
        ORDER BY created_at DESC
        LIMIT $3
        "#,
        user_id.0,
        subject_id.0,
        MAXIMUM_RECENT_QUESTIONS,
    )
    .fetch_all(database)
    .await?;
    Ok(questions.into_iter().map(String::from).collect())
}

pub async fn find_previous_inquiries(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    parent_inquiry_id: Option<InquiryId>,
) -> ApplicationResult<Vec<Inquiry>> {
    let Some(inquiry_id) = parent_inquiry_id else {
        return Ok(Vec::new());
    };
    let chain = find_inquiry_chain(database, user_id, subject_id, inquiry_id).await?;
    match chain.is_empty() {
        true => Err(ApplicationError::NotFound),
        false => Ok(chain),
    }
}

async fn find_inquiry_chain(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    last_inquiry_id: InquiryId,
) -> sqlx::Result<Vec<Inquiry>> {
    sqlx::query_as!(
        Inquiry,
        r#"
        WITH RECURSIVE chain AS (
            SELECT id, parent_inquiry_id, chapter_id, question, explanation, depth, 0 AS distance
            FROM inquiries
            WHERE user_id = $1 AND subject_id = $2 AND id = $3
            UNION ALL
            SELECT
                parent.id,
                parent.parent_inquiry_id,
                parent.chapter_id,
                parent.question,
                parent.explanation,
                parent.depth,
                chain.distance + 1
            FROM inquiries AS parent
            JOIN chain ON parent.id = chain.parent_inquiry_id
        )
        SELECT
            id AS "id!: InquiryId",
            parent_inquiry_id AS "parent_inquiry_id: InquiryId",
            chapter_id AS "chapter_id: ChapterId",
            question AS "question!: Private<String>",
            explanation AS "explanation!: Private<String>",
            depth AS "depth!: InquiryDepth"
        FROM chain
        ORDER BY distance DESC
        "#,
        user_id.0,
        subject_id.0,
        last_inquiry_id.0,
    )
    .fetch_all(database)
    .await
}
