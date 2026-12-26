use anyhow::Context;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use super::connection::LanguageModelConnection;
use crate::{accounts::user::UserId, server::encryption::EncryptionKey};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct ConnectionId(pub Uuid);

pub struct SavedConnection {
    pub id: ConnectionId,
    pub connection: LanguageModelConnection,
}

struct EncryptedConnection {
    id: ConnectionId,
    encrypted_connection: Vec<u8>,
}

pub enum ConnectionSelection {
    Selected,
    NotFound,
}

impl EncryptedConnection {
    fn decrypt(
        self,
        encryption_key: &EncryptionKey,
        user_id: UserId,
    ) -> anyhow::Result<SavedConnection> {
        let serialized_connection =
            encryption_key.decrypt(&self.encrypted_connection, user_id.0.as_bytes())?;
        let connection = serde_json::from_slice(&serialized_connection)
            .context("the stored language model connection is invalid")?;
        Ok(SavedConnection {
            id: self.id,
            connection,
        })
    }
}

fn encrypt_connection(
    encryption_key: &EncryptionKey,
    user_id: UserId,
    connection: &LanguageModelConnection,
) -> anyhow::Result<Vec<u8>> {
    let serialized_connection = serde_json::to_vec(connection)?;
    encryption_key.encrypt(&serialized_connection, user_id.0.as_bytes())
}

pub async fn find_connections(
    database: &PgPool,
    encryption_key: &EncryptionKey,
    user_id: UserId,
) -> anyhow::Result<Vec<SavedConnection>> {
    sqlx::query_as!(
        EncryptedConnection,
        r#"
        SELECT id AS "id: ConnectionId", encrypted_connection
        FROM language_model_connections
        WHERE user_id = $1
        ORDER BY created_at
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await?
    .into_iter()
    .map(|connection| connection.decrypt(encryption_key, user_id))
    .collect()
}

pub async fn find_connection(
    database: &PgPool,
    encryption_key: &EncryptionKey,
    user_id: UserId,
    connection_id: ConnectionId,
) -> anyhow::Result<Option<SavedConnection>> {
    sqlx::query_as!(
        EncryptedConnection,
        r#"
        SELECT id AS "id: ConnectionId", encrypted_connection
        FROM language_model_connections
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        connection_id.0,
    )
    .fetch_optional(database)
    .await?
    .map(|connection| connection.decrypt(encryption_key, user_id))
    .transpose()
}

pub async fn find_selected_connection(
    database: &PgPool,
    encryption_key: &EncryptionKey,
    user_id: UserId,
) -> anyhow::Result<Option<SavedConnection>> {
    sqlx::query_as!(
        EncryptedConnection,
        r#"
        SELECT connections.id AS "id: ConnectionId", connections.encrypted_connection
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
    .await?
    .map(|connection| connection.decrypt(encryption_key, user_id))
    .transpose()
}

pub async fn insert_connection(
    database: &PgPool,
    encryption_key: &EncryptionKey,
    user_id: UserId,
    connection: &LanguageModelConnection,
) -> anyhow::Result<ConnectionId> {
    let connection_id = ConnectionId(Uuid::now_v7());
    sqlx::query!(
        r#"
        INSERT INTO language_model_connections (id, user_id, encrypted_connection)
        VALUES ($1, $2, $3)
        "#,
        connection_id.0,
        user_id.0,
        encrypt_connection(encryption_key, user_id, connection)?,
    )
    .execute(database)
    .await?;
    Ok(connection_id)
}

pub async fn update_connection(
    database: &PgPool,
    encryption_key: &EncryptionKey,
    user_id: UserId,
    saved_connection: &SavedConnection,
) -> anyhow::Result<()> {
    sqlx::query!(
        r#"
        UPDATE language_model_connections
        SET encrypted_connection = $3
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        saved_connection.id.0,
        encrypt_connection(encryption_key, user_id, &saved_connection.connection)?,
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
