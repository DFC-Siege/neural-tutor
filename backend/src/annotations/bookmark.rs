use serde::Serialize;
use sqlx::PgPool;

use crate::{
    accounts::user::UserId, knowledge_graph::subject::SubjectId, learning::inquiry::InquiryId,
};

#[derive(Serialize)]
pub struct Bookmark {
    pub inquiry_id: InquiryId,
    pub subject_id: SubjectId,
    pub question: String,
}

pub async fn find_bookmarks(database: &PgPool, user_id: UserId) -> sqlx::Result<Vec<Bookmark>> {
    sqlx::query_as!(
        Bookmark,
        r#"
        SELECT
            inquiries.id AS "inquiry_id: InquiryId",
            inquiries.subject_id AS "subject_id: SubjectId",
            inquiries.question
        FROM bookmarks
        JOIN inquiries ON inquiries.id = bookmarks.inquiry_id
        WHERE bookmarks.user_id = $1
        ORDER BY bookmarks.created_at
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn insert_bookmark(
    database: &PgPool,
    user_id: UserId,
    inquiry_id: InquiryId,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO bookmarks (inquiry_id, user_id)
        SELECT id, user_id FROM inquiries WHERE user_id = $1 AND id = $2
        ON CONFLICT DO NOTHING
        "#,
        user_id.0,
        inquiry_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn delete_bookmark(
    database: &PgPool,
    user_id: UserId,
    inquiry_id: InquiryId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM bookmarks WHERE user_id = $1 AND inquiry_id = $2",
        user_id.0,
        inquiry_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
