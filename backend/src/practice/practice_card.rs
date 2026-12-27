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
pub struct PracticeCardId(pub Uuid);

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewPracticeCard {
    pub language_code: String,
    pub category: String,
    pub front: String,
    pub back: String,
    pub pronunciation: String,
    pub example: String,
    pub example_translation: String,
}

#[derive(Serialize)]
pub struct PracticeCard {
    pub id: PracticeCardId,
    pub subject_id: SubjectId,
    pub language_code: Option<String>,
    pub category: String,
    pub front: String,
    pub back: String,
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

pub async fn insert_cards(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    cards: &[NewPracticeCard],
) -> sqlx::Result<()> {
    let complete_cards = cards
        .iter()
        .filter(|card| !card.front.trim().is_empty() && !card.back.trim().is_empty());
    for card in complete_cards {
        sqlx::query!(
            r#"
            INSERT INTO practice_cards (
                id, user_id, subject_id, language_code, category,
                front, back, pronunciation, example, example_translation
            )
            VALUES ($1, $2, $3, NULLIF($4, ''), $5, $6, $7, $8, $9, $10)
            ON CONFLICT DO NOTHING
            "#,
            Uuid::now_v7(),
            user_id.0,
            subject_id.0,
            card.language_code.trim(),
            card.category.trim(),
            card.front.trim(),
            card.back.trim(),
            card.pronunciation.trim(),
            card.example.trim(),
            card.example_translation.trim(),
        )
        .execute(&mut *database)
        .await?;
    }
    Ok(())
}

pub async fn find_cards(database: &PgPool, user_id: UserId) -> sqlx::Result<Vec<PracticeCard>> {
    sqlx::query_as!(
        PracticeCard,
        r#"
        SELECT
            id AS "id: PracticeCardId",
            subject_id AS "subject_id: SubjectId",
            language_code,
            category,
            front,
            back,
            pronunciation,
            example,
            example_translation,
            level AS "level: MasteryLevel",
            next_review_at
        FROM practice_cards
        WHERE user_id = $1
        ORDER BY next_review_at, created_at
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn describe_cards_of_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<String>> {
    let cards = sqlx::query!(
        r#"
        SELECT category, front
        FROM practice_cards
        WHERE user_id = $1 AND subject_id = $2
        ORDER BY created_at
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await?;
    Ok(cards
        .into_iter()
        .map(|card| format!("{} ({})", card.front, card.category))
        .collect())
}

pub async fn find_card_level(
    database: &PgPool,
    user_id: UserId,
    card_id: PracticeCardId,
) -> sqlx::Result<Option<MasteryLevel>> {
    sqlx::query_scalar!(
        r#"
        SELECT level AS "level: MasteryLevel"
        FROM practice_cards
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        card_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn update_card_level(
    database: &PgPool,
    user_id: UserId,
    card_id: PracticeCardId,
    level: MasteryLevel,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE practice_cards SET level = $3, next_review_at = $4 WHERE user_id = $1 AND id = $2",
        user_id.0,
        card_id.0,
        level as MasteryLevel,
        level.next_review_at(),
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn delete_card(
    database: &PgPool,
    user_id: UserId,
    card_id: PracticeCardId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM practice_cards WHERE user_id = $1 AND id = $2",
        user_id.0,
        card_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
