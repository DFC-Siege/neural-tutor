use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::accounts::{
    credentials::EmailAddress,
    password::PasswordHash,
    session::{SESSION_DURATION, SessionToken},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct AdministratorId(pub Uuid);

#[derive(Serialize)]
pub struct Administrator {
    pub id: AdministratorId,
    pub email: String,
}

pub struct AdministratorWithPassword {
    pub administrator: Administrator,
    pub password_hash: PasswordHash,
}

pub enum AdministratorInsertion {
    Inserted,
    EmailAlreadyRegistered,
}

pub async fn insert_administrator(
    database: &PgPool,
    email: &EmailAddress,
    password_hash: &PasswordHash,
) -> sqlx::Result<AdministratorInsertion> {
    let result = sqlx::query!(
        r#"
        INSERT INTO administrators (id, email, password_hash)
        VALUES ($1, $2, $3)
        ON CONFLICT DO NOTHING
        "#,
        Uuid::now_v7(),
        email.as_str(),
        password_hash.as_str(),
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => AdministratorInsertion::EmailAlreadyRegistered,
        _ => AdministratorInsertion::Inserted,
    })
}

pub async fn find_administrators(database: &PgPool) -> sqlx::Result<Vec<Administrator>> {
    sqlx::query_as!(
        Administrator,
        r#"SELECT id AS "id: AdministratorId", email FROM administrators ORDER BY created_at"#,
    )
    .fetch_all(database)
    .await
}

pub async fn find_administrator_with_password(
    database: &PgPool,
    email: &EmailAddress,
) -> sqlx::Result<Option<AdministratorWithPassword>> {
    let row = sqlx::query!(
        r#"
        SELECT id AS "id: AdministratorId", email, password_hash
        FROM administrators
        WHERE lower(email) = lower($1)
        "#,
        email.as_str(),
    )
    .fetch_optional(database)
    .await?;
    Ok(row.map(|row| AdministratorWithPassword {
        administrator: Administrator {
            id: row.id,
            email: row.email,
        },
        password_hash: PasswordHash::from_stored_value(row.password_hash),
    }))
}

pub async fn delete_administrator(
    database: &PgPool,
    administrator_id: AdministratorId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM administrators WHERE id = $1",
        administrator_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}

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
        "DELETE FROM administrator_sessions WHERE token_hash = $1 OR expires_at <= now()",
        token.calculate_hash(),
    )
    .execute(database)
    .await?;
    Ok(())
}
