use base64::{Engine, prelude::BASE64_STANDARD};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{image_format::ImageFormat, inquiry::InquiryId};
use crate::{
    accounts::user::UserId,
    language_models::providers::PromptImage,
    privacy::private::{Private, PrivateBytes},
    server::application_error::{ApplicationError, ApplicationResult},
};

const MAXIMUM_IMAGES: usize = 4;
const MAXIMUM_IMAGE_BYTES: usize = 3_500_000;
const MAXIMUM_EARLIER_IMAGES: usize = 4;
pub const MAXIMUM_QUESTION_BYTES: usize = 20_000_000;

pub struct QuestionImage {
    format: ImageFormat,
    data: Vec<u8>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum StoredMedia {
    QuestionImage {
        format: ImageFormat,
    },
    #[serde(other)]
    Other,
}

impl QuestionImage {
    pub fn parse_all(encoded_images: &[String]) -> ApplicationResult<Vec<Self>> {
        if encoded_images.len() > MAXIMUM_IMAGES {
            return Err(ApplicationError::InvalidInput("Add at most 4 images"));
        }
        encoded_images
            .iter()
            .map(|image| Self::parse(image))
            .collect()
    }

    fn parse(encoded_image: &str) -> ApplicationResult<Self> {
        let unusable = ApplicationError::InvalidInput("Use a PNG, JPEG, GIF or WebP image");
        let Ok(data) = BASE64_STANDARD.decode(encoded_image) else {
            return Err(unusable);
        };
        if data.len() > MAXIMUM_IMAGE_BYTES {
            return Err(ApplicationError::InvalidInput("This image is too large"));
        }
        let format = ImageFormat::detect(&data).ok_or(unusable)?;
        Ok(Self { format, data })
    }

    pub fn to_prompt_image(&self) -> PromptImage {
        PromptImage {
            content_type: self.format.content_type(),
            data: self.data.clone(),
        }
    }
}

pub async fn insert_question_images(
    database: &mut PgConnection,
    user_id: UserId,
    inquiry_id: InquiryId,
    images: &[QuestionImage],
) -> sqlx::Result<()> {
    for QuestionImage { format, data } in images {
        sqlx::query!(
            r#"
            INSERT INTO media (id, user_id, inquiry_id, caption, content, image_data)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
            Uuid::now_v7(),
            user_id.0,
            inquiry_id.0,
            Private("") as _,
            Private(StoredMedia::QuestionImage { format: *format }) as _,
            PrivateBytes(data.clone()) as _,
        )
        .execute(&mut *database)
        .await?;
    }
    Ok(())
}

pub async fn find_question_images(
    database: &PgPool,
    user_id: UserId,
    inquiry_ids: &[InquiryId],
) -> sqlx::Result<Vec<PromptImage>> {
    let inquiry_ids: Vec<_> = inquiry_ids.iter().map(|id| id.0).collect();
    let media = sqlx::query!(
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
    .await?;
    let stored_images: Vec<(Uuid, ImageFormat)> = media
        .into_iter()
        .filter_map(|item| match item.content.0 {
            StoredMedia::QuestionImage { format } => Some((item.id, format)),
            StoredMedia::Other => None,
        })
        .collect();
    let first_index = stored_images.len().saturating_sub(MAXIMUM_EARLIER_IMAGES);
    let mut images = Vec::new();
    for (id, format) in &stored_images[first_index..] {
        let data = sqlx::query_scalar!(
            r#"SELECT image_data AS "image_data!: PrivateBytes" FROM media WHERE id = $1"#,
            id,
        )
        .fetch_optional(database)
        .await?;
        images.extend(data.map(|PrivateBytes(data)| PromptImage {
            content_type: format.content_type(),
            data,
        }));
    }
    Ok(images)
}
