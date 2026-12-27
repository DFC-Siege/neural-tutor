use sqlx::PgPool;

use super::{SharedModelId, available::AvailableSharedModel, task::ModelTask};
use crate::{
    accounts::user::UserId,
    server::application_error::{ApplicationError, ApplicationResult},
};

const BACKGROUND_SHARE: i32 = 2;

pub enum RequestAllowance {
    Unlimited,
    Monthly(MonthlyAllowance),
}

pub struct MonthlyAllowance {
    database: PgPool,
    user_id: UserId,
    shared_model_id: SharedModelId,
    limit: i32,
    background_limit: i32,
    used_request_count: i32,
}

impl MonthlyAllowance {
    pub fn new(database: PgPool, user_id: UserId, model: &AvailableSharedModel) -> Self {
        let limit = model.monthly_request_limit;
        Self {
            database,
            user_id,
            shared_model_id: model.id,
            limit,
            background_limit: match model.tasks.contains(&ModelTask::Lessons) {
                true => limit / BACKGROUND_SHARE,
                false => limit,
            },
            used_request_count: model.used_request_count,
        }
    }

    async fn spend_request(&self) -> ApplicationResult<()> {
        let result = sqlx::query!(
            r#"
            INSERT INTO shared_model_usage AS usage
                (user_id, shared_model_id, month, request_count)
            VALUES ($1, $2, date_trunc('month', now()), 1)
            ON CONFLICT (user_id, shared_model_id, month) DO UPDATE
            SET request_count = usage.request_count + 1
            WHERE usage.request_count < $3
            "#,
            self.user_id.0,
            self.shared_model_id.0,
            self.limit,
        )
        .execute(&self.database)
        .await?;
        match result.rows_affected() {
            0 => Err(ApplicationError::SharedModelLimitReached),
            _ => Ok(()),
        }
    }
}

impl RequestAllowance {
    pub fn has_requests_for_background_work(&self) -> bool {
        match self {
            Self::Unlimited => true,
            Self::Monthly(allowance) => allowance.used_request_count < allowance.background_limit,
        }
    }

    pub fn keep_requests_for_lessons(&mut self) {
        if let Self::Monthly(allowance) = self {
            allowance.limit = allowance.background_limit;
        }
    }

    pub async fn spend_request(&self) -> ApplicationResult<()> {
        match self {
            Self::Unlimited => Ok(()),
            Self::Monthly(allowance) => allowance.spend_request().await,
        }
    }
}
