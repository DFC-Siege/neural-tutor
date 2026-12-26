use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::accounts::{credentials::EmailAddress, password::PasswordHash};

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

pub enum AdministratorChange {
    Changed,
    NotFound,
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

pub async fn replace_administrator_password(
    database: &PgPool,
    email: &EmailAddress,
    password_hash: &PasswordHash,
) -> sqlx::Result<AdministratorChange> {
    let mut transaction = database.begin().await?;
    let changed_id = sqlx::query_scalar!(
        r#"
        UPDATE administrators
        SET password_hash = $2
        WHERE lower(email) = lower($1)
        RETURNING id
        "#,
        email.as_str(),
        password_hash.as_str(),
    )
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(administrator_id) = changed_id else {
        return Ok(AdministratorChange::NotFound);
    };
    sqlx::query!(
        "DELETE FROM administrator_sessions WHERE administrator_id = $1",
        administrator_id,
    )
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(AdministratorChange::Changed)
}
