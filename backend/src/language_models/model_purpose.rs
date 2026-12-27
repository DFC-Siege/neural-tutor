use serde::Deserialize;
use sqlx::PgPool;

use super::saved_connection::{ConnectionId, ConnectionSelection};
use crate::accounts::user::UserId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "language_model_purpose", rename_all = "snake_case")]
pub enum ModelPurpose {
    WebSearch,
    LessonReview,
    ToolBuilding,
}

pub async fn find_connection_id_for(
    database: &PgPool,
    user_id: UserId,
    purpose: ModelPurpose,
) -> sqlx::Result<Option<ConnectionId>> {
    sqlx::query_scalar!(
        r#"
        SELECT connection_id AS "connection_id: ConnectionId"
        FROM language_model_purposes
        WHERE user_id = $1 AND purpose = $2
        "#,
        user_id.0,
        purpose as ModelPurpose,
    )
    .fetch_optional(database)
    .await
}

pub async fn select_connection_for(
    database: &PgPool,
    user_id: UserId,
    purpose: ModelPurpose,
    connection_id: ConnectionId,
) -> sqlx::Result<ConnectionSelection> {
    let result = sqlx::query!(
        r#"
        INSERT INTO language_model_purposes (user_id, purpose, connection_id)
        SELECT user_id, $2, id FROM language_model_connections WHERE user_id = $1 AND id = $3
        ON CONFLICT (user_id, purpose) DO UPDATE
        SET connection_id = excluded.connection_id, selected_at = now(), paused_until = NULL
        "#,
        user_id.0,
        purpose as ModelPurpose,
        connection_id.0,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => ConnectionSelection::NotFound,
        _ => ConnectionSelection::Selected,
    })
}

pub async fn clear_purpose(
    database: &PgPool,
    user_id: UserId,
    purpose: ModelPurpose,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM language_model_purposes WHERE user_id = $1 AND purpose = $2",
        user_id.0,
        purpose as ModelPurpose,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn pause_purpose(
    database: &PgPool,
    user_id: UserId,
    purpose: ModelPurpose,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        UPDATE language_model_purposes
        SET paused_until = now() + interval '15 minutes'
        WHERE user_id = $1 AND purpose = $2
        "#,
        user_id.0,
        purpose as ModelPurpose,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn resume_paused_work(database: &PgPool) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE language_model_purposes SET paused_until = NULL WHERE paused_until IS NOT NULL"
    )
    .execute(database)
    .await?;
    Ok(())
}
