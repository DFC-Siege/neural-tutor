use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgExecutor, PgPool, types::Json};
use uuid::Uuid;

use super::{
    custom_tool::{CustomToolId, FilledInput, ToolInput, fill_inputs},
    tool_name::pick_free_name_of_user,
};
use crate::accounts::user::UserId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct SharedToolId(pub Uuid);

#[derive(Serialize)]
pub struct SharedTool {
    id: SharedToolId,
    name: String,
    description: String,
    code: String,
    inputs: Vec<FilledInput>,
}

pub async fn find_shared_tools(database: impl PgExecutor<'_>) -> sqlx::Result<Vec<SharedTool>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            id AS "id: SharedToolId",
            name,
            description,
            code,
            inputs AS "inputs: Json<Vec<ToolInput>>",
            example_values AS "example_values: Json<Vec<String>>"
        FROM shared_tools
        ORDER BY name
        "#,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| SharedTool {
            id: row.id,
            name: row.name,
            description: row.description,
            code: row.code,
            inputs: fill_inputs(row.inputs.0, row.example_values.0),
        })
        .collect())
}

pub async fn find_addable_tool_ids(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Vec<SharedToolId>> {
    sqlx::query_scalar!(
        r#"
        SELECT id AS "id: SharedToolId"
        FROM shared_tools
        WHERE NOT EXISTS (
            SELECT FROM custom_tools WHERE user_id = $1 AND shared_tool_id = shared_tools.id
        )
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn copy_shared_tool(
    database: &mut PgConnection,
    user_id: UserId,
    shared_tool_id: SharedToolId,
) -> sqlx::Result<Option<CustomToolId>> {
    sqlx::query!(
        "DELETE FROM dismissed_shared_tools WHERE user_id = $1 AND shared_tool_id = $2",
        user_id.0,
        shared_tool_id.0,
    )
    .execute(&mut *database)
    .await?;
    if let Some(copy_id) = find_copy(database, user_id, shared_tool_id).await? {
        return Ok(Some(copy_id));
    }
    let shared_name = sqlx::query_scalar!(
        "SELECT name FROM shared_tools WHERE id = $1",
        shared_tool_id.0
    )
    .fetch_optional(&mut *database)
    .await?;
    let Some(shared_name) = shared_name else {
        return Ok(None);
    };
    let copy_id = CustomToolId(Uuid::now_v7());
    let name = pick_free_name_of_user(database, user_id, copy_id, &shared_name).await?;
    sqlx::query!(
        r#"
        INSERT INTO custom_tools (
            id, user_id, purpose, inputs, state, name, description, code, example_values,
            reviewed_version, shared_tool_id
        )
        SELECT $1, $2, description, inputs, 'built', $4, description, code, example_values, 1, id
        FROM shared_tools
        WHERE id = $3
        ON CONFLICT (user_id, shared_tool_id) DO NOTHING
        "#,
        copy_id.0,
        user_id.0,
        shared_tool_id.0,
        name,
    )
    .execute(&mut *database)
    .await?;
    find_copy(database, user_id, shared_tool_id).await
}

async fn find_copy(
    database: &mut PgConnection,
    user_id: UserId,
    shared_tool_id: SharedToolId,
) -> sqlx::Result<Option<CustomToolId>> {
    sqlx::query_scalar!(
        r#"
        SELECT id AS "id: CustomToolId"
        FROM custom_tools
        WHERE user_id = $1 AND shared_tool_id = $2
        "#,
        user_id.0,
        shared_tool_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn delete_shared_tool(
    database: &PgPool,
    shared_tool_id: SharedToolId,
) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM shared_tools WHERE id = $1", shared_tool_id.0)
        .execute(database)
        .await?;
    Ok(())
}
