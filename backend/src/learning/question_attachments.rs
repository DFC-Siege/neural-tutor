use serde::Deserialize;
use sqlx::PgPool;

use super::question_image::QuestionImage;
use crate::{
    accounts::user::UserId,
    server::application_error::ApplicationResult,
    sources::attached_file::{AttachedFile, FileRequest},
};

pub const MAXIMUM_QUESTION_BYTES: usize = 32_000_000;
const NAMING_CHARACTERS: usize = 1_500;

#[derive(Deserialize)]
pub struct AttachmentRequest {
    #[serde(default)]
    images: Vec<String>,
    #[serde(default)]
    files: Vec<FileRequest>,
}

#[derive(Default)]
pub struct QuestionAttachments {
    pub images: Vec<QuestionImage>,
    pub files: Vec<AttachedFile>,
}

impl QuestionAttachments {
    pub async fn receive(
        database: &PgPool,
        user_id: UserId,
        request: &AttachmentRequest,
    ) -> ApplicationResult<Self> {
        let images = QuestionImage::parse_all(&request.images)?;
        let mut files = AttachedFile::parse_all(&request.files)?;
        for file in &mut files {
            file.recognize(database, user_id).await?;
        }
        Ok(Self { images, files })
    }

    pub fn is_empty(&self) -> bool {
        self.images.is_empty() && self.files.is_empty()
    }

    pub fn describe_start_of_files(&self) -> String {
        self.files
            .iter()
            .map(|file| {
                let passages = file.passages.iter();
                let text: String = passages
                    .flat_map(|passage| passage.content.chars())
                    .take(NAMING_CHARACTERS)
                    .collect();
                format!("\n\nStart of the attached file {}:\n{text}", file.name)
            })
            .collect()
    }
}
