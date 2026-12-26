use sqlx::PgPool;

use super::saved_connection::{ConnectionId, ConnectionSelection};
use crate::accounts::user::UserId;

pub async fn find_web_search_connection_id(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Option<ConnectionId>> {
    sqlx::query_scalar!(
        r#"
        SELECT connection_id AS "connection_id: ConnectionId"
        FROM web_search_selections
        WHERE user_id = $1
        "#,
        user_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn select_web_search_connection(
    database: &PgPool,
    user_id: UserId,
    connection_id: ConnectionId,
) -> sqlx::Result<ConnectionSelection> {
    let result = sqlx::query!(
        r#"
        INSERT INTO web_search_selections (user_id, connection_id)
        SELECT user_id, id FROM language_model_connections WHERE user_id = $1 AND id = $2
        ON CONFLICT (user_id) DO UPDATE SET connection_id = excluded.connection_id
        "#,
        user_id.0,
        connection_id.0,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => ConnectionSelection::NotFound,
        _ => ConnectionSelection::Selected,
    })
}

pub async fn stop_web_search(database: &PgPool, user_id: UserId) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM web_search_selections WHERE user_id = $1",
        user_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
