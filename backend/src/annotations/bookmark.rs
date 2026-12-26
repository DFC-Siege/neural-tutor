use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    learning::inquiry::InquiryId,
    server::application_error::{ApplicationError, ApplicationResult},
};

const MAXIMUM_QUOTE_CHARACTERS: usize = 20_000;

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

#[derive(Deserialize)]
pub struct HighlightRequest {
    start_position: i32,
    end_position: i32,
    quote: String,
}

pub struct Highlight {
    start_position: i32,
    end_position: i32,
    quote: String,
}

pub enum BookmarkInsertion {
    Inserted,
    InquiryNotFound,
}

impl TryFrom<HighlightRequest> for Highlight {
    type Error = ApplicationError;

    fn try_from(request: HighlightRequest) -> ApplicationResult<Self> {
        let HighlightRequest {
            start_position,
            end_position,
            quote,
        } = request;
        let is_valid_range = 0 <= start_position && start_position < end_position;
        let is_valid_quote =
            !quote.trim().is_empty() && quote.chars().count() <= MAXIMUM_QUOTE_CHARACTERS;
        if !is_valid_range || !is_valid_quote {
            return Err(ApplicationError::InvalidInput("Select some text first"));
        }
        Ok(Self {
            start_position,
            end_position,
            quote,
        })
    }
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
            bookmarks.quote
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

pub async fn replace_overlapping_bookmarks(
    database: &PgPool,
    user_id: UserId,
    inquiry_id: InquiryId,
    highlight: &Highlight,
) -> sqlx::Result<BookmarkInsertion> {
    let mut transaction = database.begin().await?;
    sqlx::query!(
        r#"
        DELETE FROM bookmarks
        WHERE user_id = $1 AND inquiry_id = $2 AND start_position < $4 AND end_position > $3
        "#,
        user_id.0,
        inquiry_id.0,
        highlight.start_position,
        highlight.end_position,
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
        highlight.quote,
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
