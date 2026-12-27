use base64::{Engine, prelude::BASE64_STANDARD};
use sqlx::{PgConnection, PgPool, types::Json};
use uuid::Uuid;

use super::{image::ImageFormat, media_item::MediaContent};
use crate::{
    accounts::user::UserId,
    language_models::providers::PromptImage,
    learning::inquiry::InquiryId,
    server::application_error::{ApplicationError, ApplicationResult},
};

const MAXIMUM_IMAGES: usize = 4;
const MAXIMUM_IMAGE_BYTES: usize = 3_500_000;
const MAXIMUM_EARLIER_IMAGES: i64 = 4;
pub const MAXIMUM_QUESTION_BYTES: usize = 20_000_000;

pub struct QuestionImage {
    format: ImageFormat,
    data: Vec<u8>,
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
            VALUES ($1, $2, $3, '', $4, $5)
            "#,
            Uuid::now_v7(),
            user_id.0,
            inquiry_id.0,
            Json(MediaContent::QuestionImage { format: *format }) as _,
            data,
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
    let rows = sqlx::query!(
        r#"
        SELECT content AS "content: Json<MediaContent>", image_data AS "image_data!"
        FROM media
        WHERE
            user_id = $1
            AND inquiry_id = ANY($2)
            AND content ->> 'kind' = 'question_image'
        ORDER BY id DESC
        LIMIT $3
        "#,
        user_id.0,
        &inquiry_ids,
        MAXIMUM_EARLIER_IMAGES,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .rev()
        .filter_map(|row| match row.content.0 {
            MediaContent::QuestionImage { format } => Some(PromptImage {
                content_type: format.content_type(),
                data: row.image_data,
            }),
            _ => None,
        })
        .collect())
}
