use serde::Serialize;
use sqlx::PgPool;

use super::SharedModelId;
use crate::accounts::user::UserId;

pub struct SharedModelAccess {
    pub user_id: UserId,
    pub details: AccessDetails,
}

#[derive(Serialize)]
pub struct AccessDetails {
    shared_model_id: SharedModelId,
    monthly_request_limit: Option<i32>,
    used_request_count: i32,
}

pub enum AccessGrant {
    Granted,
    NotFound,
}

pub async fn find_shared_model_access(database: &PgPool) -> sqlx::Result<Vec<SharedModelAccess>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            access.user_id AS "user_id: UserId",
            access.shared_model_id AS "shared_model_id: SharedModelId",
            access.monthly_request_limit,
            coalesce(usage.request_count, 0) AS "used_request_count!"
        FROM shared_model_access AS access
        LEFT JOIN shared_model_usage AS usage
            ON usage.user_id = access.user_id
            AND usage.shared_model_id = access.shared_model_id
            AND usage.month = date_trunc('month', now())
        "#
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| SharedModelAccess {
            user_id: row.user_id,
            details: AccessDetails {
                shared_model_id: row.shared_model_id,
                monthly_request_limit: row.monthly_request_limit,
                used_request_count: row.used_request_count,
            },
        })
        .collect())
}

pub async fn grant_access(
    database: &PgPool,
    user_id: UserId,
    id: SharedModelId,
    monthly_request_limit: Option<i32>,
) -> sqlx::Result<AccessGrant> {
    let result = sqlx::query!(
        r#"
        INSERT INTO shared_model_access (user_id, shared_model_id, monthly_request_limit)
        SELECT users.id, shared_models.id, $3
        FROM users, shared_models
        WHERE users.id = $1 AND shared_models.id = $2
        ON CONFLICT (user_id, shared_model_id) DO UPDATE
        SET monthly_request_limit = excluded.monthly_request_limit
        "#,
        user_id.0,
        id.0,
        monthly_request_limit,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => AccessGrant::NotFound,
        _ => AccessGrant::Granted,
    })
}

pub async fn withdraw_access(
    database: &PgPool,
    user_id: UserId,
    id: SharedModelId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM shared_model_access WHERE user_id = $1 AND shared_model_id = $2",
        user_id.0,
        id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
