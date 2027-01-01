use std::collections::HashSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgExecutor, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

use super::card_category::{has_group, normalize_category};
use crate::{
    accounts::user::UserId,
    knowledge_graph::{mastery_level::MasteryLevel, subject::SubjectId},
    privacy::{fingerprint::fingerprint_card, private::Private},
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
) -> sqlx::Result<Vec<PracticeCardId>> {
    let mut card_ids = Vec::new();
    let known_cards: HashSet<String> = find_known_cards(&mut *database, user_id, subject_id)
        .await?
        .iter()
        .map(|card| identify_card(&card.front.0, &card.back.0))
        .collect();
    let complete_cards = cards.iter().filter(|card| {
        let identity = identify_card(card.front.trim(), card.back.trim());
        !card.front.trim().is_empty()
            && !card.back.trim().is_empty()
            && !known_cards.contains(&identity)
    });
    for card in complete_cards {
        let card_id = PracticeCardId(Uuid::now_v7());
        let language_code = Some(card.language_code.trim()).filter(|code| !code.is_empty());
        sqlx::query!(
            r#"
            INSERT INTO practice_cards (
                id, user_id, subject_id, language_code, category,
                front, back, pronunciation, example, example_translation, fingerprint
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            ON CONFLICT DO NOTHING
            "#,
            card_id.0,
            user_id.0,
            subject_id.0,
            Private(language_code) as _,
            Private(normalize_category(&card.category)) as _,
            Private(card.front.trim()) as _,
            Private(card.back.trim()) as _,
            Private(card.pronunciation.trim()) as _,
            Private(card.example.trim()) as _,
            Private(card.example_translation.trim()) as _,
            fingerprint_card(language_code, card.front.trim(), card.back.trim())?,
        )
        .execute(&mut *database)
        .await?;
        card_ids.push(card_id);
    }
    Ok(card_ids)
}

pub async fn find_cards(database: &PgPool, user_id: UserId) -> sqlx::Result<Vec<PracticeCard>> {
    sqlx::query_as!(
        PracticeCard,
        r#"
        SELECT
            id AS "id: PracticeCardId",
            subject_id AS "subject_id: SubjectId",
            language_code AS "language_code: Private<Option<String>>",
            category AS "category: Private<String>",
            front AS "front: Private<String>",
            back AS "back: Private<String>",
            pronunciation AS "pronunciation: Private<String>",
            example AS "example: Private<String>",
            example_translation AS "example_translation: Private<String>",
            level AS "level: MasteryLevel",
            next_review_at
        FROM practice_cards
        WHERE user_id = $1
        ORDER BY next_review_at, created_at, id
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

struct KnownCard {
    category: Private<String>,
    front: Private<String>,
    back: Private<String>,
}

fn identify_card(front: &str, back: &str) -> String {
    format!("{front}\0{back}").to_lowercase()
}

async fn find_known_cards(
    database: impl PgExecutor<'_>,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<KnownCard>> {
    sqlx::query_as!(
        KnownCard,
        r#"
        SELECT
            category AS "category: Private<String>",
            front AS "front: Private<String>",
            back AS "back: Private<String>"
        FROM practice_cards
        WHERE user_id = $1 AND subject_id = $2
        ORDER BY created_at
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn describe_cards_of_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<String>> {
    let cards = find_known_cards(database, user_id, subject_id).await?;
    Ok(cards
        .into_iter()
        .map(|card| format!("{} = {} ({})", card.front.0, card.back.0, card.category.0))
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

pub async fn save_card_group(
    database: &PgPool,
    user_id: UserId,
    card_id: PracticeCardId,
    category: &str,
) -> sqlx::Result<()> {
    let mut transaction = database.begin().await?;
    let current_category = sqlx::query_scalar!(
        r#"
        SELECT category AS "category: Private<String>"
        FROM practice_cards
        WHERE user_id = $1 AND id = $2
        FOR UPDATE
        "#,
        user_id.0,
        card_id.0,
    )
    .fetch_optional(&mut *transaction)
    .await?;
    if current_category.is_some_and(|current| !has_group(&current.0)) {
        sqlx::query!(
            "UPDATE practice_cards SET category = $3 WHERE user_id = $1 AND id = $2",
            user_id.0,
            card_id.0,
            Private(category) as _,
        )
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await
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
