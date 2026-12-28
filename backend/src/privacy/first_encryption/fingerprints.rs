use serde_json::Value;
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

use crate::{
    accounts::user::UserId,
    privacy::{
        fingerprint::{
            fingerprint_address, fingerprint_card, fingerprint_category, fingerprint_title,
        },
        private::Private,
    },
};

pub async fn insert_fingerprints(
    database: &mut PgConnection,
    user_id: UserId,
) -> anyhow::Result<()> {
    let categories = sqlx::query!(
        r#"SELECT id, name AS "name: Private<String>" FROM categories WHERE user_id = $1"#,
        user_id.0,
    )
    .fetch_all(&mut *database)
    .await?;
    for row in categories {
        let fingerprint = fingerprint_category(&row.name.0)?;
        insert_unless_taken(database, "categories", row.id, fingerprint).await?;
    }
    let subjects = sqlx::query!(
        r#"SELECT id, title AS "title: Private<String>" FROM subjects WHERE user_id = $1"#,
        user_id.0,
    )
    .fetch_all(&mut *database)
    .await?;
    for row in subjects {
        let fingerprint = fingerprint_title(&row.title.0)?;
        insert_unless_taken(database, "subjects", row.id, fingerprint).await?;
    }
    let suggestions = sqlx::query!(
        r#"SELECT id, title AS "title: Private<String>" FROM subject_suggestions WHERE user_id = $1"#,
        user_id.0,
    )
    .fetch_all(&mut *database)
    .await?;
    for row in suggestions {
        let fingerprint = fingerprint_title(&row.title.0)?;
        insert_unless_taken(database, "subject_suggestions", row.id, fingerprint).await?;
    }
    let sources = sqlx::query!(
        r#"SELECT id, origin AS "origin: Private<Value>" FROM sources WHERE user_id = $1"#,
        user_id.0,
    )
    .fetch_all(&mut *database)
    .await?;
    for row in sources {
        if let Some(url) = row.origin.0["url"].as_str() {
            let fingerprint = fingerprint_address(url)?;
            insert_unless_taken(database, "sources", row.id, fingerprint).await?;
        }
    }
    let cards = sqlx::query!(
        r#"
        SELECT
            id,
            language_code AS "language_code: Private<Option<String>>",
            category AS "category: Private<String>",
            front AS "front: Private<String>"
        FROM practice_cards
        WHERE user_id = $1
        "#,
        user_id.0,
    )
    .fetch_all(&mut *database)
    .await?;
    for row in cards {
        let language_code = row.language_code.0.as_deref();
        let fingerprint = fingerprint_card(language_code, &row.category.0, &row.front.0)?;
        insert_unless_taken(database, "practice_cards", row.id, fingerprint).await?;
    }
    Ok(())
}

async fn insert_unless_taken(
    database: &mut PgConnection,
    table: &str,
    id: Uuid,
    fingerprint: Vec<u8>,
) -> anyhow::Result<()> {
    let mut attempt = database.begin().await?;
    let command = format!("UPDATE {table} SET fingerprint = $2 WHERE id = $1");
    let result = sqlx::query(AssertSqlSafe(command))
        .bind(id)
        .bind(fingerprint)
        .execute(&mut *attempt)
        .await;
    match result {
        Ok(_) => attempt.commit().await?,
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            attempt.rollback().await?;
        }
        Err(error) => return Err(error.into()),
    }
    Ok(())
}
