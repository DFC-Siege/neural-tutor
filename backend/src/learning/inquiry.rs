use std::collections::HashMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{plan::chapter::ChapterId, question::Question};
use crate::{
    privacy::private::Private,
    {accounts::user::UserId, knowledge_graph::subject::SubjectId},
};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, sqlx::Type,
)]
#[sqlx(transparent)]
pub struct InquiryId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "inquiry_depth", rename_all = "snake_case")]
pub enum InquiryDepth {
    GoesDeeper,
    Definition,
    Axiom,
    EmpiricalFact,
    OpenQuestion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InquiryPlacement {
    Introduction,
    Chapter(ChapterId),
    FollowUp(InquiryId),
}

#[derive(Serialize)]
pub struct Inquiry {
    pub id: InquiryId,
    pub parent_inquiry_id: Option<InquiryId>,
    pub chapter_id: Option<ChapterId>,
    pub question: String,
    pub explanation: String,
    pub depth: InquiryDepth,
}

pub struct NewInquiry<'a> {
    pub subject_id: SubjectId,
    pub placement: InquiryPlacement,
    pub question: &'a Question,
    pub explanation: &'a str,
    pub depth: InquiryDepth,
}

impl From<Option<InquiryId>> for InquiryPlacement {
    fn from(parent_inquiry_id: Option<InquiryId>) -> Self {
        parent_inquiry_id.map_or(Self::Introduction, Self::FollowUp)
    }
}

pub async fn count_inquiries_by_subject(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<HashMap<SubjectId, i64>> {
    let rows = sqlx::query!(
        r#"
        SELECT subject_id AS "subject_id: SubjectId", count(*) AS "inquiry_count!"
        FROM inquiries
        WHERE user_id = $1
        GROUP BY subject_id
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.subject_id, row.inquiry_count))
        .collect())
}

pub async fn find_inquiries_of_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<Inquiry>> {
    sqlx::query_as!(
        Inquiry,
        r#"
        SELECT
            id AS "id: InquiryId",
            parent_inquiry_id AS "parent_inquiry_id: InquiryId",
            chapter_id AS "chapter_id: ChapterId",
            question AS "question: Private<String>",
            explanation AS "explanation: Private<String>",
            depth AS "depth: InquiryDepth"
        FROM inquiries
        WHERE user_id = $1 AND subject_id = $2
        ORDER BY created_at
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn find_chapter_lesson(
    database: &mut PgConnection,
    user_id: UserId,
    chapter_id: ChapterId,
) -> sqlx::Result<Option<InquiryId>> {
    sqlx::query_scalar!(
        r#"
        SELECT id AS "id: InquiryId"
        FROM inquiries
        WHERE user_id = $1 AND chapter_id = $2 AND parent_inquiry_id IS NULL
        LIMIT 1
        "#,
        user_id.0,
        chapter_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn find_inquiry(
    database: &PgPool,
    user_id: UserId,
    inquiry_id: InquiryId,
) -> sqlx::Result<Option<Inquiry>> {
    sqlx::query_as!(
        Inquiry,
        r#"
        SELECT
            id AS "id: InquiryId",
            parent_inquiry_id AS "parent_inquiry_id: InquiryId",
            chapter_id AS "chapter_id: ChapterId",
            question AS "question: Private<String>",
            explanation AS "explanation: Private<String>",
            depth AS "depth: InquiryDepth"
        FROM inquiries
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        inquiry_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn find_subject_of_inquiry(
    database: &PgPool,
    user_id: UserId,
    inquiry_id: InquiryId,
) -> sqlx::Result<Option<SubjectId>> {
    sqlx::query_scalar!(
        r#"
        SELECT subject_id AS "subject_id: SubjectId"
        FROM inquiries
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        inquiry_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn insert_inquiry(
    database: &mut PgConnection,
    user_id: UserId,
    inquiry: NewInquiry<'_>,
) -> sqlx::Result<InquiryId> {
    let (parent_inquiry_id, chapter_id) = match inquiry.placement {
        InquiryPlacement::Introduction => (None, None),
        InquiryPlacement::Chapter(chapter_id) => (None, Some(chapter_id)),
        InquiryPlacement::FollowUp(inquiry_id) => (Some(inquiry_id), None),
    };
    sqlx::query_scalar!(
        r#"
        INSERT INTO inquiries
            (id, user_id, subject_id, parent_inquiry_id, chapter_id, question, explanation, depth)
        VALUES (
            $1, $2, $3, $4,
            coalesce(
                (SELECT chapter_id FROM inquiries WHERE user_id = $2 AND id = $4),
                (SELECT id FROM chapters WHERE user_id = $2 AND subject_id = $3 AND id = $5)
            ),
            $6, $7, $8
        )
        RETURNING id AS "id: InquiryId"
        "#,
        Uuid::now_v7(),
        user_id.0,
        inquiry.subject_id.0,
        parent_inquiry_id.map(|id| id.0),
        chapter_id.map(|id| id.0),
        Private(inquiry.question.as_str()) as _,
        Private(inquiry.explanation) as _,
        inquiry.depth as InquiryDepth,
    )
    .fetch_one(database)
    .await
}

pub async fn lock_explanation(
    database: &mut PgConnection,
    user_id: UserId,
    inquiry_id: InquiryId,
) -> sqlx::Result<Option<String>> {
    let explanation = sqlx::query_scalar!(
        r#"
        SELECT explanation AS "explanation: Private<String>"
        FROM inquiries
        WHERE user_id = $1 AND id = $2
        FOR UPDATE
        "#,
        user_id.0,
        inquiry_id.0,
    )
    .fetch_optional(database)
    .await?;
    Ok(explanation.map(String::from))
}

pub async fn replace_explanation(
    database: &mut PgConnection,
    inquiry_id: InquiryId,
    explanation: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE inquiries SET explanation = $2 WHERE id = $1",
        inquiry_id.0,
        Private(explanation) as _,
    )
    .execute(database)
    .await?;
    Ok(())
}
