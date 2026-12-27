use serde::Serialize;
use sqlx::PgPool;
use time::OffsetDateTime;

use crate::accounts::{password::PasswordHash, user::UserId};

#[derive(Serialize)]
pub struct ManagedUser {
    pub id: UserId,
    pub email: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    pub subject_count: i64,
    pub may_use_shared_model: bool,
    pub shared_request_count: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SharedModelAccess {
    Allowed,
    Refused,
}

pub enum UserChange {
    Changed,
    NotFound,
}

pub async fn find_managed_users(database: &PgPool) -> sqlx::Result<Vec<ManagedUser>> {
    sqlx::query_as!(
        ManagedUser,
        r#"
        SELECT
            users.id AS "id: UserId",
            users.email,
            users.created_at,
            (SELECT count(*) FROM subjects WHERE user_id = users.id) AS "subject_count!",
            users.may_use_shared_model,
            coalesce(usage.request_count, 0) AS "shared_request_count!"
        FROM users
        LEFT JOIN shared_model_usage AS usage
            ON usage.user_id = users.id AND usage.month = date_trunc('month', now())
        ORDER BY users.created_at
        "#,
    )
    .fetch_all(database)
    .await
}

pub async fn replace_password(
    database: &PgPool,
    user_id: UserId,
    password_hash: &PasswordHash,
) -> sqlx::Result<UserChange> {
    let mut transaction = database.begin().await?;
    let result = sqlx::query!(
        r#"
        UPDATE users
        SET password_hash = $2, content_key_by_password = NULL, password_is_temporary = true
        WHERE id = $1
        "#,
        user_id.0,
        password_hash.as_str(),
    )
    .execute(&mut *transaction)
    .await?;
    sqlx::query!("DELETE FROM sessions WHERE user_id = $1", user_id.0)
        .execute(&mut *transaction)
        .await?;
    sqlx::query!("DELETE FROM access_tokens WHERE user_id = $1", user_id.0)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(describe_change(result.rows_affected()))
}

pub async fn change_shared_model_access(
    database: &PgPool,
    user_id: UserId,
    access: SharedModelAccess,
) -> sqlx::Result<UserChange> {
    let result = sqlx::query!(
        "UPDATE users SET may_use_shared_model = $2 WHERE id = $1",
        user_id.0,
        access == SharedModelAccess::Allowed,
    )
    .execute(database)
    .await?;
    Ok(describe_change(result.rows_affected()))
}

pub async fn delete_user(database: &PgPool, user_id: UserId) -> sqlx::Result<UserChange> {
    let result = sqlx::query!("DELETE FROM users WHERE id = $1", user_id.0)
        .execute(database)
        .await?;
    Ok(describe_change(result.rows_affected()))
}

fn describe_change(changed_rows: u64) -> UserChange {
    match changed_rows {
        0 => UserChange::NotFound,
        _ => UserChange::Changed,
    }
}
