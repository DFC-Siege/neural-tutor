use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use super::{image_format::ImageFormat, inquiry::InquiryId};
use crate::{accounts::user::UserId, privacy::private::Private, sources::source::SourceId};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StoredMedia {
    QuestionImage {
        format: ImageFormat,
    },
    QuestionFile {
        source_id: SourceId,
    },
    #[serde(other)]
    Other,
}

pub struct StoredMediaItem {
    pub id: Uuid,
    pub content: Private<StoredMedia>,
}

pub async fn find_stored_media(
    database: &PgPool,
    user_id: UserId,
    inquiry_ids: &[InquiryId],
) -> sqlx::Result<Vec<StoredMediaItem>> {
    let inquiry_ids: Vec<_> = inquiry_ids.iter().map(|id| id.0).collect();
    sqlx::query_as!(
        StoredMediaItem,
        r#"
        SELECT id, content AS "content: Private<StoredMedia>"
        FROM media
        WHERE user_id = $1 AND inquiry_id = ANY($2)
        ORDER BY id
        "#,
        user_id.0,
        &inquiry_ids,
    )
    .fetch_all(database)
    .await
}
