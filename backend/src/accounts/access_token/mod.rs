pub mod routes;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::accounts::user::UserId;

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
        Self(format!("graph_learning_{random_part}"))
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
    user_id: UserId,
    name: &str,
) -> sqlx::Result<AccessToken> {
    let token = AccessToken::generate();
    sqlx::query!(
        "INSERT INTO access_tokens (id, user_id, name, token_hash) VALUES ($1, $2, $3, $4)",
        Uuid::now_v7(),
        user_id.0,
        name,
        token.calculate_hash(),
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

pub async fn find_user_id_by_access_token(
    database: &PgPool,
    token: &AccessToken,
) -> sqlx::Result<Option<UserId>> {
    sqlx::query_scalar!(
        r#"SELECT user_id AS "user_id: UserId" FROM access_tokens WHERE token_hash = $1"#,
        token.calculate_hash(),
    )
    .fetch_optional(database)
    .await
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
