use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use super::connection::LanguageModelConnection;
use crate::{accounts::user::UserId, privacy::private::Private};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct ConnectionId(pub Uuid);

pub struct SavedConnection {
    pub id: ConnectionId,
    pub connection: LanguageModelConnection,
}

pub enum ConnectionSelection {
    Selected,
    NotFound,
}

pub async fn find_connections(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Vec<SavedConnection>> {
    sqlx::query_as!(
        SavedConnection,
        r#"
        SELECT
            id AS "id: ConnectionId",
            encrypted_connection AS "connection: Private<LanguageModelConnection>"
        FROM language_model_connections
        WHERE user_id = $1
        ORDER BY created_at
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn find_connection(
    database: &PgPool,
    user_id: UserId,
    connection_id: ConnectionId,
) -> sqlx::Result<Option<SavedConnection>> {
    sqlx::query_as!(
        SavedConnection,
        r#"
        SELECT
            id AS "id: ConnectionId",
            encrypted_connection AS "connection: Private<LanguageModelConnection>"
        FROM language_model_connections
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        connection_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn find_selected_connection(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Option<SavedConnection>> {
    sqlx::query_as!(
        SavedConnection,
        r#"
        SELECT
            connections.id AS "id: ConnectionId",
            connections.encrypted_connection AS "connection: Private<LanguageModelConnection>"
        FROM language_model_connections AS connections
        LEFT JOIN language_model_selections AS selections
            ON selections.connection_id = connections.id
        WHERE connections.user_id = $1
        ORDER BY selections.connection_id IS NULL, connections.created_at
        LIMIT 1
        "#,
        user_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn insert_connection(
    database: &PgPool,
    user_id: UserId,
    connection: &LanguageModelConnection,
) -> sqlx::Result<ConnectionId> {
    let connection_id = ConnectionId(Uuid::now_v7());
    sqlx::query!(
        r#"
        INSERT INTO language_model_connections (id, user_id, encrypted_connection)
        VALUES ($1, $2, $3)
        "#,
        connection_id.0,
        user_id.0,
        Private(connection) as _,
    )
    .execute(database)
    .await?;
    Ok(connection_id)
}

pub async fn update_connection(
    database: &PgPool,
    user_id: UserId,
    saved_connection: &SavedConnection,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        UPDATE language_model_connections
        SET encrypted_connection = $3
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        saved_connection.id.0,
        Private(&saved_connection.connection) as _,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn select_connection(
    database: &PgPool,
    user_id: UserId,
    connection_id: ConnectionId,
) -> sqlx::Result<ConnectionSelection> {
    let result = sqlx::query!(
        r#"
        INSERT INTO language_model_selections (user_id, connection_id)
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

pub async fn delete_connection(
    database: &PgPool,
    user_id: UserId,
    connection_id: ConnectionId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM language_model_connections WHERE user_id = $1 AND id = $2",
        user_id.0,
        connection_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
