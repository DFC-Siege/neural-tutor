use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    learning::inquiry::InquiryId,
    practice::{card_text::CardText, practice_card::PracticeCardId},
    privacy::private::Private,
};

pub async fn link_cards_to_lesson(
    database: &mut PgConnection,
    inquiry_id: InquiryId,
    card_ids: &[PracticeCardId],
) -> sqlx::Result<()> {
    let card_ids: Vec<Uuid> = card_ids.iter().map(|id| id.0).collect();
    sqlx::query!(
        "UPDATE practice_cards SET inquiry_id = $1 WHERE id = ANY($2)",
        inquiry_id.0,
        &card_ids,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn find_cards_of_lesson(
    database: &mut PgConnection,
    inquiry_id: InquiryId,
) -> sqlx::Result<Vec<(PracticeCardId, CardText)>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            id AS "id: PracticeCardId",
            language_code AS "language_code: Private<Option<String>>",
            front AS "front: Private<String>",
            back AS "back: Private<String>",
            pronunciation AS "pronunciation: Private<String>",
            example AS "example: Private<String>",
            example_translation AS "example_translation: Private<String>"
        FROM practice_cards
        WHERE inquiry_id = $1
        ORDER BY id
        "#,
        inquiry_id.0,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let card = CardText {
                language_code: row.language_code.0,
                front: row.front.0,
                back: row.back.0,
                pronunciation: row.pronunciation.0,
                example: row.example.0,
                example_translation: row.example_translation.0,
            };
            (row.id, card)
        })
        .collect())
}
