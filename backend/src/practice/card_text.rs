use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use super::practice_card::PracticeCardId;
use crate::privacy::{fingerprint::fingerprint_card, private::Private};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CardText {
    pub language_code: Option<String>,
    pub front: String,
    pub back: String,
    pub pronunciation: String,
    pub example: String,
    pub example_translation: String,
}

impl CardText {
    pub fn map_texts(self, mut change: impl FnMut(&'static str, String) -> String) -> Self {
        Self {
            language_code: self.language_code,
            front: change("front", self.front),
            back: change("back", self.back),
            pronunciation: change("pronunciation", self.pronunciation),
            example: change("example", self.example),
            example_translation: change("translation of the example", self.example_translation),
        }
    }
}

pub async fn replace_card_text(
    database: &mut PgConnection,
    card_id: PracticeCardId,
    card: &CardText,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        r#"
        UPDATE practice_cards
        SET front = $2, back = $3, pronunciation = $4, example = $5, example_translation = $6,
            fingerprint = $7
        WHERE id = $1 AND NOT EXISTS (
            SELECT FROM practice_cards AS other_cards
            WHERE other_cards.subject_id = practice_cards.subject_id
                AND other_cards.fingerprint = $7
                AND other_cards.id <> $1
        )
        "#,
        card_id.0,
        Private(&card.front) as _,
        Private(&card.back) as _,
        Private(&card.pronunciation) as _,
        Private(&card.example) as _,
        Private(&card.example_translation) as _,
        fingerprint_card(card.language_code.as_deref(), &card.front, &card.back)?,
    )
    .execute(database)
    .await?;
    Ok(result.rows_affected() > 0)
}
