use anyhow::Context;
use sqlx::{PgPool, types::Json};

use super::{SharedModelId, task::ModelTask};
use crate::{
    accounts::user::UserId,
    language_models::{connection::LanguageModelConnection, display_name::DisplayName},
    server::application_error::{ApplicationError, ApplicationResult},
};

pub struct AvailableSharedModel {
    pub id: SharedModelId,
    pub name: Option<DisplayName>,
    pub connection: LanguageModelConnection,
    pub tasks: Vec<ModelTask>,
    pub monthly_request_limit: i32,
    pub used_request_count: i32,
    pub is_default: bool,
}

pub async fn find_available_shared_models(
    database: &PgPool,
    user_id: UserId,
) -> anyhow::Result<Vec<AvailableSharedModel>> {
    sqlx::query_as!(
        AvailableSharedModel,
        r#"
        SELECT
            shared_models.id AS "id: SharedModelId",
            shared_models.name AS "name: DisplayName",
            shared_models.connection AS "connection: Json<LanguageModelConnection>",
            shared_models.tasks AS "tasks: Vec<ModelTask>",
            coalesce(
                access.monthly_request_limit, shared_models.monthly_request_limit
            ) AS "monthly_request_limit!",
            coalesce(usage.request_count, 0) AS "used_request_count!",
            shared_models.is_default
        FROM shared_model_access AS access
        JOIN shared_models ON shared_models.id = access.shared_model_id
        LEFT JOIN shared_model_usage AS usage
            ON usage.user_id = access.user_id
            AND usage.shared_model_id = access.shared_model_id
            AND usage.month = date_trunc('month', now())
        WHERE access.user_id = $1
        ORDER BY shared_models.is_default DESC, shared_models.id
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
    .context("could not load the shared language models")
}

pub async fn require_shared_model(
    database: &PgPool,
    user_id: UserId,
    id: SharedModelId,
) -> ApplicationResult<AvailableSharedModel> {
    find_available_shared_models(database, user_id)
        .await?
        .into_iter()
        .find(|model| model.id == id)
        .ok_or(ApplicationError::SharedModelUnavailable)
}

pub async fn require_shared_model_for(
    database: &PgPool,
    user_id: UserId,
    id: SharedModelId,
    task: ModelTask,
) -> ApplicationResult<AvailableSharedModel> {
    let model = require_shared_model(database, user_id, id).await?;
    match model.tasks.contains(&task) {
        true => Ok(model),
        false => Err(ApplicationError::SharedModelNotForTask),
    }
}
