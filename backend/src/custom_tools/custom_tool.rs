use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool, types::Json};
use uuid::Uuid;

use crate::accounts::user::UserId;

const MAXIMUM_TOOLS_IN_CATALOG: i64 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct CustomToolId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct CustomToolUseId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "custom_tool_state", rename_all = "snake_case")]
pub enum CustomToolState {
    Requested,
    Built,
    Crashed,
    Repaired,
    Broken,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsableRevision {
    Built,
    Repaired,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolInput {
    pub name: String,
    pub description: String,
}

pub struct CatalogTool {
    pub id: CustomToolId,
    pub name: String,
    pub description: String,
    pub inputs: Json<Vec<ToolInput>>,
}

pub async fn find_catalog(
    database: impl sqlx::PgExecutor<'_>,
    user_id: UserId,
) -> sqlx::Result<Vec<CatalogTool>> {
    sqlx::query_as!(
        CatalogTool,
        r#"
        SELECT
            id AS "id: CustomToolId",
            name AS "name!",
            description AS "description!",
            inputs AS "inputs: Json<Vec<ToolInput>>"
        FROM custom_tools
        WHERE
            user_id = $1
            AND state IN ('built', 'repaired')
            AND NOT EXISTS (
                SELECT FROM custom_tool_uses WHERE tool_id = custom_tools.id AND has_failed
            )
        ORDER BY created_at DESC
        LIMIT $2
        "#,
        user_id.0,
        MAXIMUM_TOOLS_IN_CATALOG,
    )
    .fetch_all(database)
    .await
}

pub async fn request_tool(
    database: &mut PgConnection,
    user_id: UserId,
    purpose: &str,
    inputs: &[ToolInput],
) -> sqlx::Result<Option<CustomToolId>> {
    sqlx::query_scalar!(
        r#"
        INSERT INTO custom_tools (id, user_id, purpose, inputs)
        SELECT $1, user_id, $3, $4
        FROM language_model_purposes
        WHERE user_id = $2 AND purpose = 'tool_building'
        RETURNING id AS "id: CustomToolId"
        "#,
        Uuid::now_v7(),
        user_id.0,
        purpose,
        Json(inputs) as _,
    )
    .fetch_optional(database)
    .await
}

pub async fn record_crash(
    database: &PgPool,
    user_id: UserId,
    use_id: CustomToolUseId,
    revision: UsableRevision,
    message: &str,
) -> sqlx::Result<()> {
    match revision {
        UsableRevision::Built => request_repair(database, user_id, use_id, message).await,
        UsableRevision::Repaired => stop_use(database, user_id, use_id).await,
    }
}

async fn request_repair(
    database: &PgPool,
    user_id: UserId,
    use_id: CustomToolUseId,
    message: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        UPDATE custom_tools
        SET state = 'crashed', crash_message = $3, attempt_count = 0
        FROM custom_tool_uses
        WHERE
            custom_tool_uses.user_id = $1
            AND custom_tool_uses.id = $2
            AND custom_tools.id = custom_tool_uses.tool_id
            AND custom_tools.state = 'built'
        "#,
        user_id.0,
        use_id.0,
        message,
    )
    .execute(database)
    .await?;
    Ok(())
}

async fn stop_use(database: &PgPool, user_id: UserId, use_id: CustomToolUseId) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE custom_tool_uses SET has_failed = true WHERE user_id = $1 AND id = $2",
        user_id.0,
        use_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
