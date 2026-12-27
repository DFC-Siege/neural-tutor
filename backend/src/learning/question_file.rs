use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    inquiry::InquiryId,
    stored_media::{StoredMedia, find_stored_media},
};
use crate::{
    accounts::user::UserId,
    privacy::private::Private,
    sources::{
        attached_file::{AttachedFile, pick_passages},
        passage::{Passage, find_passages_of_source},
        source::SourceId,
    },
};

#[derive(Default)]
pub struct FileExcerpts {
    pub new_names: Vec<String>,
    pub earlier_names: Vec<String>,
    pub source_ids: Vec<SourceId>,
    pub passages: Vec<Passage>,
    pub left_out_count: usize,
}

pub struct FileSearch<'a> {
    pub new_files: &'a [AttachedFile],
    pub previous_inquiry_ids: &'a [InquiryId],
    pub query: &'a str,
    pub maximum_passages: usize,
}

pub async fn find_file_excerpts(
    database: &PgPool,
    user_id: UserId,
    search: FileSearch<'_>,
) -> sqlx::Result<FileExcerpts> {
    let mut excerpts = FileExcerpts::default();
    let mut passages = Vec::new();
    for file in search.new_files {
        excerpts.new_names.push(file.name.clone());
        excerpts.source_ids.push(file.source_id);
        passages.extend_from_slice(&file.passages);
    }
    for item in find_stored_media(database, user_id, search.previous_inquiry_ids).await? {
        let StoredMedia::QuestionFile { source_id } = item.content.0 else {
            continue;
        };
        if excerpts.source_ids.contains(&source_id) {
            continue;
        }
        let earlier_passages = find_passages_of_source(database, user_id, source_id).await?;
        if let Some(passage) = earlier_passages.first() {
            excerpts.earlier_names.push(passage.source_title.clone());
            excerpts.source_ids.push(source_id);
            passages.extend(earlier_passages);
        }
    }
    let passage_count = passages.len();
    excerpts.passages = pick_passages(passages, search.query, search.maximum_passages);
    excerpts.left_out_count = passage_count - excerpts.passages.len();
    Ok(excerpts)
}

pub async fn insert_question_files(
    database: &mut PgConnection,
    user_id: UserId,
    inquiry_id: InquiryId,
    files: &[AttachedFile],
    source_ids: &[SourceId],
) -> sqlx::Result<()> {
    for (file, &source_id) in files.iter().zip(source_ids) {
        sqlx::query!(
            r#"
            INSERT INTO media (id, user_id, inquiry_id, caption, content)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            Uuid::now_v7(),
            user_id.0,
            inquiry_id.0,
            Private(&file.name) as _,
            Private(StoredMedia::QuestionFile { source_id }) as _,
        )
        .execute(&mut *database)
        .await?;
    }
    Ok(())
}
