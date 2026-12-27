use std::collections::HashMap;

use serde::Serialize;
use sqlx::PgPool;
use time::OffsetDateTime;

use crate::{
    accounts::{password::PasswordHash, user::UserId},
    language_models::shared_model::access::{AccessDetails, find_shared_model_access},
};

#[derive(Serialize)]
pub struct ManagedUser {
    pub id: UserId,
    pub email: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    pub subject_count: i64,
    pub shared_models: Vec<AccessDetails>,
}

pub enum UserChange {
    Changed,
    NotFound,
}

pub async fn find_managed_users(database: &PgPool) -> sqlx::Result<Vec<ManagedUser>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            users.id AS "id: UserId",
            users.email,
            users.created_at,
            (SELECT count(*) FROM subjects WHERE user_id = users.id) AS "subject_count!"
        FROM users
        ORDER BY users.created_at
        "#,
    )
    .fetch_all(database)
    .await?;
    let mut access_by_user: HashMap<UserId, Vec<AccessDetails>> = HashMap::new();
    for access in find_shared_model_access(database).await? {
        let details = access_by_user.entry(access.user_id).or_default();
        details.push(access.details);
    }
    Ok(rows
        .into_iter()
        .map(|row| ManagedUser {
            id: row.id,
            email: row.email,
            created_at: row.created_at,
            subject_count: row.subject_count,
            shared_models: access_by_user.remove(&row.id).unwrap_or_default(),
        })
        .collect())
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
