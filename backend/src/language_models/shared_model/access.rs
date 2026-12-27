use sqlx::PgPool;

use super::{SharedModel, find_shared_model};
use crate::{
    accounts::user::UserId,
    server::application_error::{ApplicationError, ApplicationResult},
};

const BACKGROUND_SHARE: i32 = 2;

pub struct AvailableSharedModel {
    pub model: SharedModel,
    pub used_request_count: i32,
}

pub enum RequestAllowance {
    Unlimited,
    Monthly {
        database: PgPool,
        user_id: UserId,
        limit: i32,
        used_request_count: i32,
    },
}

impl RequestAllowance {
    pub fn has_requests_for_background_work(&self) -> bool {
        match self {
            Self::Unlimited => true,
            Self::Monthly {
                limit,
                used_request_count,
                ..
            } => *used_request_count < limit / BACKGROUND_SHARE,
        }
    }

    pub async fn spend_request(&self) -> ApplicationResult<()> {
        let Self::Monthly {
            database,
            user_id,
            limit,
            ..
        } = self
        else {
            return Ok(());
        };
        let result = sqlx::query!(
            r#"
            INSERT INTO shared_model_usage AS usage (user_id, month, request_count)
            VALUES ($1, date_trunc('month', now()), 1)
            ON CONFLICT (user_id, month) DO UPDATE
            SET request_count = usage.request_count + 1
            WHERE usage.request_count < $2
            "#,
            user_id.0,
            limit,
        )
        .execute(database)
        .await?;
        match result.rows_affected() {
            0 => Err(ApplicationError::SharedModelLimitReached),
            _ => Ok(()),
        }
    }
}

pub async fn find_available_shared_model(
    database: &PgPool,
    user_id: UserId,
) -> anyhow::Result<Option<AvailableSharedModel>> {
    let used_request_count = sqlx::query_scalar!(
        r#"
        SELECT coalesce(usage.request_count, 0) AS "request_count!"
        FROM users
        LEFT JOIN shared_model_usage AS usage
            ON usage.user_id = users.id AND usage.month = date_trunc('month', now())
        WHERE users.id = $1 AND users.may_use_shared_model
        "#,
        user_id.0,
    )
    .fetch_optional(database)
    .await?;
    let Some(used_request_count) = used_request_count else {
        return Ok(None);
    };
    let model = find_shared_model(database).await?;
    Ok(model.map(|model| AvailableSharedModel {
        model,
        used_request_count,
    }))
}
