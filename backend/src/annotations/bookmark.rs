use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use super::passage::SelectedPassage;
use crate::{
    accounts::user::UserId, knowledge_graph::subject::SubjectId, learning::inquiry::InquiryId,
    privacy::private::Private,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct BookmarkId(pub Uuid);

#[derive(Serialize)]
pub struct Bookmark {
    pub id: BookmarkId,
    pub inquiry_id: InquiryId,
    pub subject_id: SubjectId,
    pub start_position: i32,
    pub end_position: i32,
    pub quote: String,
}

pub enum BookmarkInsertion {
    Inserted,
    InquiryNotFound,
}

pub async fn find_bookmarks(database: &PgPool, user_id: UserId) -> sqlx::Result<Vec<Bookmark>> {
    sqlx::query_as!(
        Bookmark,
        r#"
        SELECT
            bookmarks.id AS "id: BookmarkId",
            inquiries.id AS "inquiry_id: InquiryId",
            inquiries.subject_id AS "subject_id: SubjectId",
            bookmarks.start_position,
            bookmarks.end_position,
            bookmarks.quote AS "quote: Private<String>"
        FROM bookmarks
        JOIN inquiries ON inquiries.id = bookmarks.inquiry_id
        WHERE bookmarks.user_id = $1
        ORDER BY inquiries.created_at, bookmarks.start_position
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn replace_bookmarks(
    database: &PgPool,
    user_id: UserId,
    inquiry_id: InquiryId,
    replaced_bookmark_ids: &[BookmarkId],
    highlight: &SelectedPassage,
) -> sqlx::Result<BookmarkInsertion> {
    let mut transaction = database.begin().await?;
    sqlx::query!(
        r#"
        DELETE FROM bookmarks
        WHERE user_id = $1 AND inquiry_id = $2 AND id = ANY($3)
        "#,
        user_id.0,
        inquiry_id.0,
        &replaced_bookmark_ids
            .iter()
            .map(|id| id.0)
            .collect::<Vec<_>>(),
    )
    .execute(&mut *transaction)
    .await?;
    let result = sqlx::query!(
        r#"
        INSERT INTO bookmarks (id, user_id, inquiry_id, start_position, end_position, quote)
        SELECT $3, user_id, id, $4, $5, $6
        FROM inquiries
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        inquiry_id.0,
        Uuid::now_v7(),
        highlight.start_position,
        highlight.end_position,
        Private(&highlight.quote) as _,
    )
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(match result.rows_affected() {
        0 => BookmarkInsertion::InquiryNotFound,
        _ => BookmarkInsertion::Inserted,
    })
}

pub async fn delete_bookmark(
    database: &PgPool,
    user_id: UserId,
    bookmark_id: BookmarkId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM bookmarks WHERE user_id = $1 AND id = $2",
        user_id.0,
        bookmark_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
