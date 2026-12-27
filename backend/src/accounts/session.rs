use sha2::{Digest, Sha256};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

use super::user::UserId;
use crate::{
    privacy::{
        content_key::ContentKey,
        locked_key::{lock_with_secret, unlock_with_secret},
    },
    server::application_error::ApplicationResult,
};

pub const SESSION_DURATION: Duration = Duration::days(30);

pub struct SessionToken(String);

impl SessionToken {
    pub fn generate() -> Self {
        Self(hex::encode(rand::random::<[u8; 32]>()))
    }

    pub fn from_cookie_value(value: &str) -> Self {
        Self(value.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn calculate_hash(&self) -> Vec<u8> {
        Sha256::digest(&self.0).to_vec()
    }
}

pub async fn create_session(
    database: &PgPool,
    key: &ContentKey,
) -> ApplicationResult<SessionToken> {
    let token = SessionToken::generate();
    sqlx::query!(
        r#"
        INSERT INTO sessions (token_hash, user_id, locked_content_key, expires_at)
        VALUES ($1, $2, $3, $4)
        "#,
        token.calculate_hash(),
        key.owner.0,
        lock_with_secret(key, token.as_str())?,
        OffsetDateTime::now_utc() + SESSION_DURATION,
    )
    .execute(database)
    .await?;
    delete_expired_sessions(database).await?;
    Ok(token)
}

pub async fn find_content_key_by_session(
    database: &PgPool,
    token: &SessionToken,
) -> ApplicationResult<Option<ContentKey>> {
    let session = sqlx::query!(
        r#"
        SELECT user_id AS "user_id: UserId", locked_content_key
        FROM sessions
        WHERE token_hash = $1 AND expires_at > now()
        "#,
        token.calculate_hash(),
    )
    .fetch_optional(database)
    .await?;
    let key = session.map(|session| {
        unlock_with_secret(&session.locked_content_key, session.user_id, token.as_str())
    });
    Ok(key.transpose()?)
}

pub async fn delete_session(database: &PgPool, token: &SessionToken) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM sessions WHERE token_hash = $1",
        token.calculate_hash(),
    )
    .execute(database)
    .await?;
    Ok(())
}

async fn delete_expired_sessions(database: &PgPool) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM sessions WHERE expires_at <= now()")
        .execute(database)
        .await?;
    Ok(())
}
