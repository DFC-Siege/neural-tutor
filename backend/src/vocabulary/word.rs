use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    accounts::user::UserId,
    knowledge_graph::{mastery_level::MasteryLevel, subject::SubjectId},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct WordId(pub Uuid);

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewWord {
    pub language_code: String,
    pub term: String,
    pub translation: String,
    pub pronunciation: String,
    pub example: String,
    pub example_translation: String,
}

#[derive(Serialize)]
pub struct Word {
    pub id: WordId,
    pub subject_id: SubjectId,
    pub language_code: String,
    pub term: String,
    pub translation: String,
    pub pronunciation: String,
    pub example: String,
    pub example_translation: String,
    pub level: MasteryLevel,
    #[serde(with = "time::serde::rfc3339")]
    pub next_review_at: OffsetDateTime,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Recall {
    Remembered,
    Forgotten,
}

pub async fn insert_words(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    words: &[NewWord],
) -> sqlx::Result<()> {
    let complete_words = words
        .iter()
        .filter(|word| !word.term.trim().is_empty() && !word.translation.trim().is_empty());
    for word in complete_words {
        sqlx::query!(
            r#"
            INSERT INTO vocabulary (
                id, user_id, subject_id, language_code,
                term, translation, pronunciation, example, example_translation
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT DO NOTHING
            "#,
            Uuid::now_v7(),
            user_id.0,
            subject_id.0,
            word.language_code.trim(),
            word.term.trim(),
            word.translation.trim(),
            word.pronunciation.trim(),
            word.example.trim(),
            word.example_translation.trim(),
        )
        .execute(&mut *database)
        .await?;
    }
    Ok(())
}

pub async fn find_words(database: &PgPool, user_id: UserId) -> sqlx::Result<Vec<Word>> {
    sqlx::query_as!(
        Word,
        r#"
        SELECT
            id AS "id: WordId",
            subject_id AS "subject_id: SubjectId",
            language_code,
            term,
            translation,
            pronunciation,
            example,
            example_translation,
            level AS "level: MasteryLevel",
            next_review_at
        FROM vocabulary
        WHERE user_id = $1
        ORDER BY next_review_at, created_at
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn count_words_of_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM vocabulary WHERE user_id = $1 AND subject_id = $2"#,
        user_id.0,
        subject_id.0,
    )
    .fetch_one(database)
    .await
}

pub async fn find_word_level(
    database: &PgPool,
    user_id: UserId,
    word_id: WordId,
) -> sqlx::Result<Option<MasteryLevel>> {
    sqlx::query_scalar!(
        r#"
        SELECT level AS "level: MasteryLevel"
        FROM vocabulary
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        word_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn update_word_level(
    database: &PgPool,
    user_id: UserId,
    word_id: WordId,
    level: MasteryLevel,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE vocabulary SET level = $3, next_review_at = $4 WHERE user_id = $1 AND id = $2",
        user_id.0,
        word_id.0,
        level as MasteryLevel,
        level.next_review_at(),
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn delete_word(database: &PgPool, user_id: UserId, word_id: WordId) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM vocabulary WHERE user_id = $1 AND id = $2",
        user_id.0,
        word_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
