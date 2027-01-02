use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

use super::plan_draft::ChapterDraft;
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    learning::related_subjects::teaching_place::refer_to_lessons_instead_of_chapters,
    privacy::private::Private,
    server::application_error::{ApplicationError, ApplicationResult},
};

pub const MAXIMUM_CHAPTERS: usize = 50;
pub const MAXIMUM_TITLE_CHARACTERS: usize = 200;
pub const MAXIMUM_GOAL_CHARACTERS: usize = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct ChapterId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "chapter_state", rename_all = "snake_case")]
pub enum ChapterState {
    Open,
    Understood,
}

pub enum ChapterChange {
    Changed,
    NotFound,
}

#[derive(Serialize)]
pub struct Chapter {
    pub id: ChapterId,
    pub title: String,
    pub goal: String,
    pub state: ChapterState,
    pub has_lesson: bool,
}

#[derive(Deserialize)]
pub struct ChapterEdit {
    id: Option<ChapterId>,
    title: String,
    goal: String,
    state: ChapterState,
}

pub async fn find_chapters(
    database: impl PgExecutor<'_>,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<Chapter>> {
    sqlx::query_as!(
        Chapter,
        r#"
        SELECT
            id AS "id: ChapterId",
            title AS "title: Private<String>",
            goal AS "goal: Private<String>",
            state AS "state: ChapterState",
            EXISTS (SELECT FROM inquiries WHERE chapter_id = chapters.id) AS "has_lesson!"
        FROM chapters
        WHERE user_id = $1 AND subject_id = $2
        ORDER BY position, id
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn remove_unopened_chapters(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        DELETE FROM chapters
        WHERE user_id = $1 AND subject_id = $2 AND state = 'open'
            AND NOT EXISTS (SELECT FROM inquiries WHERE chapter_id = chapters.id)
        "#,
        user_id.0,
        subject_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn append_chapters(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    drafts: &[ChapterDraft],
) -> sqlx::Result<()> {
    let last_position = sqlx::query_scalar!(
        r#"SELECT coalesce(max(position), 0) AS "position!" FROM chapters WHERE subject_id = $1"#,
        subject_id.0,
    )
    .fetch_one(&mut *database)
    .await?;
    for (position, draft) in (last_position + 1..).zip(drafts) {
        let ChapterDraft { title, goal } = draft;
        insert_chapter(database, user_id, subject_id, position, title, goal).await?;
    }
    Ok(())
}

pub async fn save_edited_chapters(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    chapters: &[ChapterEdit],
) -> ApplicationResult<()> {
    if chapters.len() > MAXIMUM_CHAPTERS || !chapters.iter().all(ChapterEdit::is_valid) {
        return Err(ApplicationError::InvalidInput(
            "Give every chapter a short title, and use at most 50 chapters",
        ));
    }
    let mut transaction = database.begin().await?;
    sqlx::query!(
        "SELECT FROM learning_plans WHERE user_id = $1 AND subject_id = $2 FOR UPDATE",
        user_id.0,
        subject_id.0,
    )
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ApplicationError::NotFound)?;

    let kept_ids: Vec<Uuid> = chapters
        .iter()
        .filter_map(|chapter| chapter.id)
        .map(|id| id.0)
        .collect();
    refer_to_lessons_instead_of_chapters(&mut transaction, user_id, subject_id).await?;
    sqlx::query!(
        "DELETE FROM chapters WHERE user_id = $1 AND subject_id = $2 AND id <> ALL($3)",
        user_id.0,
        subject_id.0,
        &kept_ids,
    )
    .execute(&mut *transaction)
    .await?;
    for (position, chapter) in (1..).zip(chapters) {
        let (title, goal) = (chapter.title.trim(), chapter.goal.trim());
        let Some(id) = chapter.id else {
            insert_chapter(&mut transaction, user_id, subject_id, position, title, goal).await?;
            continue;
        };
        let result = sqlx::query!(
            r#"
            UPDATE chapters SET position = $4, title = $5, goal = $6, state = $7
            WHERE user_id = $1 AND subject_id = $2 AND id = $3
            "#,
            user_id.0,
            subject_id.0,
            id.0,
            position,
            Private(title) as _,
            Private(goal) as _,
            chapter.state as ChapterState,
        )
        .execute(&mut *transaction)
        .await?;
        if result.rows_affected() == 0 {
            return Err(ApplicationError::NotFound);
        }
    }
    transaction.commit().await?;
    Ok(())
}

pub async fn change_chapter_state(
    database: &mut PgConnection,
    user_id: UserId,
    chapter_id: ChapterId,
    state: ChapterState,
) -> sqlx::Result<ChapterChange> {
    let result = sqlx::query!(
        "UPDATE chapters SET state = $3 WHERE user_id = $1 AND id = $2",
        user_id.0,
        chapter_id.0,
        state as ChapterState,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => ChapterChange::NotFound,
        _ => ChapterChange::Changed,
    })
}

async fn insert_chapter(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    position: i32,
    title: &str,
    goal: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO chapters (id, user_id, subject_id, position, title, goal)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
        Uuid::now_v7(),
        user_id.0,
        subject_id.0,
        position,
        Private(title) as _,
        Private(goal) as _,
    )
    .execute(database)
    .await?;
    Ok(())
}

impl Chapter {
    pub fn is_opened(&self) -> bool {
        self.has_lesson || self.state == ChapterState::Understood
    }
}

impl ChapterEdit {
    fn is_valid(&self) -> bool {
        (1..=MAXIMUM_TITLE_CHARACTERS).contains(&self.title.trim().chars().count())
            && self.goal.chars().count() <= MAXIMUM_GOAL_CHARACTERS
    }
}
