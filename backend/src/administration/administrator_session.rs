use sqlx::PgPool;
use time::OffsetDateTime;

use super::administrator::{Administrator, AdministratorId};
use crate::accounts::session::{SESSION_DURATION, SessionToken};

pub async fn create_administrator_session(
    database: &PgPool,
    administrator_id: AdministratorId,
) -> sqlx::Result<SessionToken> {
    let token = SessionToken::generate();
    sqlx::query!(
        r#"
        INSERT INTO administrator_sessions (token_hash, administrator_id, expires_at)
        VALUES ($1, $2, $3)
        "#,
        token.calculate_hash(),
        administrator_id.0,
        OffsetDateTime::now_utc() + SESSION_DURATION,
    )
    .execute(database)
    .await?;
    delete_expired_sessions(database).await?;
    Ok(token)
}

pub async fn find_administrator_by_session(
    database: &PgPool,
    token: &SessionToken,
) -> sqlx::Result<Option<Administrator>> {
    sqlx::query_as!(
        Administrator,
        r#"
        SELECT administrators.id AS "id: AdministratorId", administrators.email
        FROM administrators
        JOIN administrator_sessions AS sessions ON sessions.administrator_id = administrators.id
        WHERE sessions.token_hash = $1 AND sessions.expires_at > now()
        "#,
        token.calculate_hash(),
    )
    .fetch_optional(database)
    .await
}

pub async fn delete_administrator_session(
    database: &PgPool,
    token: &SessionToken,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM administrator_sessions WHERE token_hash = $1",
        token.calculate_hash(),
    )
    .execute(database)
    .await?;
    Ok(())
}

async fn delete_expired_sessions(database: &PgPool) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM administrator_sessions WHERE expires_at <= now()")
        .execute(database)
        .await?;
    Ok(())
}
