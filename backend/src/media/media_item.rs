use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use super::{diagram::Diagram, video::YoutubeVideoId};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    learning::{
        image_format::ImageFormat, inquiry::InquiryId, lessons::saved_lesson::lock_knowledge_graph,
        removal::find_media_of_file,
    },
    privacy::private::{Private, PrivateBytes},
    sources::source::{SourceId, unlink_source_from_subject},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct MediaId(pub Uuid);

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MediaContent {
    Diagram(Diagram),
    Image { format: ImageFormat },
    QuestionImage { format: ImageFormat },
    QuestionFile { source_id: SourceId },
    YoutubeVideo { video_id: YoutubeVideoId },
}

pub enum NewMediaContent {
    Diagram(Diagram),
    Image { format: ImageFormat, data: Vec<u8> },
    YoutubeVideo { video_id: YoutubeVideoId },
}

#[derive(Serialize)]
pub struct MediaItem {
    pub id: MediaId,
    pub inquiry_id: InquiryId,
    pub caption: String,
    pub content: Private<MediaContent>,
}

pub struct StoredImage {
    pub format: ImageFormat,
    pub data: Vec<u8>,
}

pub enum MediaInsertion {
    Inserted,
    InquiryNotFound,
}

pub async fn insert_media(
    database: &PgPool,
    user_id: UserId,
    inquiry_id: InquiryId,
    caption: &str,
    content: NewMediaContent,
) -> sqlx::Result<MediaInsertion> {
    let (content, image_data) = match content {
        NewMediaContent::Diagram(diagram) => (MediaContent::Diagram(diagram), None),
        NewMediaContent::Image { format, data } => (MediaContent::Image { format }, Some(data)),
        NewMediaContent::YoutubeVideo { video_id } => {
            (MediaContent::YoutubeVideo { video_id }, None)
        }
    };
    let result = sqlx::query!(
        r#"
        INSERT INTO media (id, user_id, inquiry_id, caption, content, image_data)
        SELECT $1, user_id, id, $4, $5, $6
        FROM inquiries
        WHERE user_id = $2 AND id = $3
        "#,
        Uuid::now_v7(),
        user_id.0,
        inquiry_id.0,
        Private(caption.trim()) as _,
        Private(content) as _,
        image_data.map(PrivateBytes) as _,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => MediaInsertion::InquiryNotFound,
        _ => MediaInsertion::Inserted,
    })
}

pub async fn find_media_of_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<MediaItem>> {
    sqlx::query_as!(
        MediaItem,
        r#"
        SELECT
            media.id AS "id: MediaId",
            media.inquiry_id AS "inquiry_id: InquiryId",
            media.caption AS "caption: Private<String>",
            media.content AS "content: Private<MediaContent>"
        FROM media
        JOIN inquiries ON inquiries.id = media.inquiry_id
        WHERE media.user_id = $1 AND inquiries.subject_id = $2
        ORDER BY media.created_at
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn find_image(
    database: &PgPool,
    user_id: UserId,
    media_id: MediaId,
) -> sqlx::Result<Option<StoredImage>> {
    let row = sqlx::query!(
        r#"
        SELECT content AS "content: Private<MediaContent>", image_data AS "image_data: PrivateBytes"
        FROM media
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        media_id.0,
    )
    .fetch_optional(database)
    .await?;
    Ok(row.and_then(|row| match (row.content.0, row.image_data) {
        (
            MediaContent::Image { format } | MediaContent::QuestionImage { format },
            Some(PrivateBytes(data)),
        ) => Some(StoredImage { format, data }),
        _ => None,
    }))
}

pub async fn delete_media(
    database: &PgPool,
    user_id: UserId,
    media_id: MediaId,
) -> sqlx::Result<()> {
    let mut transaction = database.begin().await?;
    lock_knowledge_graph(&mut transaction, user_id).await?;
    let deleted_item = sqlx::query!(
        r#"
        DELETE FROM media
        USING inquiries
        WHERE media.user_id = $1 AND media.id = $2 AND inquiries.id = media.inquiry_id
        RETURNING
            media.content AS "content: Private<MediaContent>",
            inquiries.subject_id AS "subject_id: SubjectId"
        "#,
        user_id.0,
        media_id.0,
    )
    .fetch_optional(&mut *transaction)
    .await?;
    if let Some(item) = deleted_item
        && let MediaContent::QuestionFile { source_id } = item.content.0
    {
        let subject_id = item.subject_id;
        let other_media =
            find_media_of_file(&mut transaction, user_id, subject_id, source_id).await?;
        if other_media.is_empty() {
            unlink_source_from_subject(&mut transaction, user_id, subject_id, source_id).await?;
        }
    }
    transaction.commit().await
}
