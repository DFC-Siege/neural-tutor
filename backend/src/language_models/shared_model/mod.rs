pub mod access;
pub mod allowance;
pub mod available;
pub mod connection_check;
pub mod default_model;
pub mod request;
pub mod task;

use anyhow::Context;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, types::Json};
use uuid::Uuid;

use self::task::ModelTask;
use super::{connection::LanguageModelConnection, display_name::DisplayName};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct SharedModelId(pub Uuid);

pub struct SharedModel {
    pub id: SharedModelId,
    pub name: Option<DisplayName>,
    pub connection: LanguageModelConnection,
    pub tasks: Vec<ModelTask>,
    pub monthly_request_limit: i32,
}

pub enum SharedModelUpdate {
    Updated,
    NotFound,
}

impl From<Json<Self>> for LanguageModelConnection {
    fn from(json: Json<Self>) -> Self {
        json.0
    }
}

pub async fn find_shared_models(database: &PgPool) -> anyhow::Result<Vec<SharedModel>> {
    sqlx::query_as!(
        SharedModel,
        r#"
        SELECT
            id AS "id: SharedModelId",
            name AS "name: DisplayName",
            connection AS "connection: Json<LanguageModelConnection>",
            tasks AS "tasks: Vec<ModelTask>",
            monthly_request_limit
        FROM shared_models
        ORDER BY id
        "#
    )
    .fetch_all(database)
    .await
    .context("could not load the shared language models")
}

pub async fn insert_shared_model(database: &PgPool, model: &SharedModel) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO shared_models (id, name, connection, tasks, monthly_request_limit)
        VALUES ($1, $2, $3, $4, $5)
        "#,
        model.id.0,
        model.name.as_ref() as _,
        Json(&model.connection) as _,
        &model.tasks as _,
        model.monthly_request_limit,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn update_shared_model(
    database: &PgPool,
    model: &SharedModel,
) -> sqlx::Result<SharedModelUpdate> {
    let result = sqlx::query!(
        r#"
        UPDATE shared_models
        SET
            name = $2,
            connection = $3,
            tasks = $4::model_task[],
            monthly_request_limit = $5,
            is_default = is_default AND 'lessons' = ANY ($4::model_task[])
        WHERE id = $1
        "#,
        model.id.0,
        model.name.as_ref() as _,
        Json(&model.connection) as _,
        &model.tasks as _,
        model.monthly_request_limit,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => SharedModelUpdate::NotFound,
        _ => SharedModelUpdate::Updated,
    })
}

pub async fn delete_shared_model(database: &PgPool, id: SharedModelId) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM shared_models WHERE id = $1", id.0)
        .execute(database)
        .await?;
    Ok(())
}
