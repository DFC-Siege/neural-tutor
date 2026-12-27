use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use super::passage::SelectedPassage;
use crate::{
    accounts::user::UserId, knowledge_graph::subject::SubjectId, learning::inquiry::InquiryId,
    privacy::private::Private,
};

const MAXIMUM_NOTE_CHARACTERS: usize = 20_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct NoteId(pub Uuid);

#[derive(Serialize)]
pub struct Note {
    pub id: NoteId,
    pub content: String,
    pub passage: Option<NotePassage>,
}

#[derive(Serialize)]
pub struct NotePassage {
    pub inquiry_id: InquiryId,
    pub start_position: i32,
    pub end_position: i32,
    pub quote: String,
}

pub struct NoteContent(String);

pub enum NoteChange {
    Saved,
    NotFound,
}

impl NoteContent {
    pub fn parse(content: &str) -> Option<Self> {
        let content = content.trim();
        let has_valid_length = (1..=MAXIMUM_NOTE_CHARACTERS).contains(&content.chars().count());
        has_valid_length.then(|| Self(content.to_owned()))
    }
}

impl NoteChange {
    fn from_changed_rows(count: u64) -> Self {
        match count {
            0 => Self::NotFound,
            _ => Self::Saved,
        }
    }
}

pub async fn find_notes(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<Note>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            id AS "id: NoteId",
            content AS "content: Private<String>",
            inquiry_id AS "inquiry_id: InquiryId",
            start_position,
            end_position,
            quote AS "quote: Private<String>"
        FROM notes
        WHERE user_id = $1 AND subject_id = $2
        ORDER BY created_at
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let passage = match (
                row.inquiry_id,
                row.start_position,
                row.end_position,
                row.quote,
            ) {
                (Some(inquiry_id), Some(start_position), Some(end_position), Some(quote)) => {
                    Some(NotePassage {
                        inquiry_id,
                        start_position,
                        end_position,
                        quote: quote.0,
                    })
                }
                _ => None,
            };
            Note {
                id: row.id,
                content: row.content.0,
                passage,
            }
        })
        .collect())
}

pub async fn insert_note(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    content: &NoteContent,
) -> sqlx::Result<NoteChange> {
    let result = sqlx::query!(
        r#"
        INSERT INTO notes (id, user_id, subject_id, content)
        SELECT $1, user_id, id, $4 FROM subjects WHERE user_id = $2 AND id = $3
        "#,
        Uuid::now_v7(),
        user_id.0,
        subject_id.0,
        Private(&content.0) as _,
    )
    .execute(database)
    .await?;
    Ok(NoteChange::from_changed_rows(result.rows_affected()))
}

pub async fn insert_passage_note(
    database: &PgPool,
    user_id: UserId,
    inquiry_id: InquiryId,
    passage: &SelectedPassage,
    content: &NoteContent,
) -> sqlx::Result<NoteChange> {
    let result = sqlx::query!(
        r#"
        INSERT INTO notes (
            id, user_id, subject_id, content, inquiry_id, start_position, end_position, quote
        )
        SELECT $1, user_id, subject_id, $4, id, $5, $6, $7
        FROM inquiries
        WHERE user_id = $2 AND id = $3
        "#,
        Uuid::now_v7(),
        user_id.0,
        inquiry_id.0,
        Private(&content.0) as _,
        passage.start_position,
        passage.end_position,
        Private(&passage.quote) as _,
    )
    .execute(database)
    .await?;
    Ok(NoteChange::from_changed_rows(result.rows_affected()))
}

pub async fn update_note(
    database: &PgPool,
    user_id: UserId,
    note_id: NoteId,
    content: &NoteContent,
) -> sqlx::Result<NoteChange> {
    let result = sqlx::query!(
        "UPDATE notes SET content = $3 WHERE user_id = $1 AND id = $2",
        user_id.0,
        note_id.0,
        Private(&content.0) as _,
    )
    .execute(database)
    .await?;
    Ok(NoteChange::from_changed_rows(result.rows_affected()))
}

pub async fn delete_note(database: &PgPool, user_id: UserId, note_id: NoteId) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM notes WHERE user_id = $1 AND id = $2",
        user_id.0,
        note_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
