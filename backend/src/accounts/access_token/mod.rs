pub mod routes;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    accounts::user::UserId,
    privacy::{
        content_key::ContentKey,
        locked_key::{lock_with_secret, unlock_with_secret},
    },
    server::application_error::ApplicationResult,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct AccessTokenId(pub Uuid);

#[derive(Serialize)]
pub struct AccessTokenSummary {
    pub id: AccessTokenId,
    pub name: String,
}

#[derive(Serialize)]
#[serde(transparent)]
pub struct AccessToken(String);

impl AccessToken {
    pub fn generate() -> Self {
        let random_part = hex::encode(rand::random::<[u8; 32]>());
        Self(format!("neural_tutor_{random_part}"))
    }

    pub fn from_header_value(value: &str) -> Option<Self> {
        value
            .strip_prefix("Bearer ")
            .map(|token| Self(token.to_owned()))
    }

    fn calculate_hash(&self) -> Vec<u8> {
        Sha256::digest(&self.0).to_vec()
    }
}

pub async fn create_access_token(
    database: &PgPool,
    key: &ContentKey,
    name: &str,
) -> ApplicationResult<AccessToken> {
    let token = AccessToken::generate();
    sqlx::query!(
        r#"
        INSERT INTO access_tokens (id, user_id, name, token_hash, locked_content_key)
        VALUES ($1, $2, $3, $4, $5)
        "#,
        Uuid::now_v7(),
        key.owner.0,
        name,
        token.calculate_hash(),
        lock_with_secret(key, &token.0)?,
    )
    .execute(database)
    .await?;
    Ok(token)
}

pub async fn find_access_tokens(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Vec<AccessTokenSummary>> {
    sqlx::query_as!(
        AccessTokenSummary,
        r#"
        SELECT id AS "id: AccessTokenId", name
        FROM access_tokens
        WHERE user_id = $1
        ORDER BY created_at
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn find_content_key_by_access_token(
    database: &PgPool,
    token: &AccessToken,
) -> ApplicationResult<Option<ContentKey>> {
    let row = sqlx::query!(
        r#"
        SELECT user_id AS "user_id: UserId", locked_content_key
        FROM access_tokens
        WHERE token_hash = $1
        "#,
        token.calculate_hash(),
    )
    .fetch_optional(database)
    .await?;
    let key = row.map(|row| unlock_with_secret(&row.locked_content_key, row.user_id, &token.0));
    Ok(key.transpose()?)
}

pub async fn delete_access_token(
    database: &PgPool,
    user_id: UserId,
    token_id: AccessTokenId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM access_tokens WHERE user_id = $1 AND id = $2",
        user_id.0,
        token_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
