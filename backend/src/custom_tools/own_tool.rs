use serde::Serialize;
use serde_json::Value;
use sqlx::{PgPool, types::Json};

use super::custom_tool::{
    BuilderChoice, CustomToolId, CustomToolState, ToolAvailability, ToolInput, UsableTool,
    fill_inputs,
};
use crate::accounts::user::UserId;

#[derive(Serialize)]
pub struct OwnTool {
    id: CustomToolId,
    purpose: String,
    lesson_count: i64,
    is_shared: bool,
    can_be_restored: bool,
    failed_change: Option<String>,
    progress: Option<Value>,
    tool: ToolAvailability,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ToolChange {
    Changed,
    NotPossible,
}

impl ToolChange {
    pub fn from_changed_rows(changed_rows: u64) -> Self {
        match changed_rows {
            0 => Self::NotPossible,
            _ => Self::Changed,
        }
    }
}

pub async fn find_own_tools(database: &PgPool, user_id: UserId) -> sqlx::Result<Vec<OwnTool>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            id AS "id: CustomToolId",
            purpose,
            state AS "state: CustomToolState",
            version,
            coalesce(name, '') AS "name!",
            coalesce(code, '') AS "code!",
            inputs AS "inputs: Json<Vec<ToolInput>>",
            example_values AS "example_values: Json<Vec<String>>",
            change_request,
            progress,
            previous_content IS NOT NULL AS "can_be_restored!",
            EXISTS (
                SELECT FROM shared_tools
                WHERE
                    shared_tools.id = custom_tools.shared_tool_id
                    AND shared_tools.code = custom_tools.code
            ) AS "is_shared!",
            (
                SELECT count(DISTINCT inquiry_id) FROM custom_tool_uses
                WHERE tool_id = custom_tools.id
            ) AS "lesson_count!",
            EXISTS (
                SELECT FROM language_model_purposes
                WHERE user_id = $1 AND language_model_purposes.purpose = 'tool_building'
            ) AS "has_builder!"
        FROM custom_tools
        WHERE user_id = $1
        ORDER BY created_at DESC
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let builder = match row.has_builder {
                true => BuilderChoice::Chosen,
                false => BuilderChoice::Missing,
            };
            let usable_tool = UsableTool {
                version: row.version,
                name: row.name,
                code: row.code,
                inputs: fill_inputs(row.inputs.0, row.example_values.0),
            };
            OwnTool {
                id: row.id,
                purpose: row.purpose,
                lesson_count: row.lesson_count,
                is_shared: row.is_shared,
                can_be_restored: row.can_be_restored,
                failed_change: row
                    .change_request
                    .filter(|_| row.state != CustomToolState::Changing),
                progress: row.progress,
                tool: ToolAvailability::describe(row.state, builder, usable_tool),
            }
        })
        .collect())
}

pub async fn request_change(
    database: &PgPool,
    user_id: UserId,
    tool_id: CustomToolId,
    change_request: &str,
) -> sqlx::Result<ToolChange> {
    let result = sqlx::query!(
        r#"
        UPDATE custom_tools
        SET state = 'changing', change_request = $3, attempt_count = 0
        FROM language_model_purposes
        WHERE
            custom_tools.user_id = $1
            AND custom_tools.id = $2
            AND state IN ('built', 'repaired')
            AND language_model_purposes.user_id = $1
            AND language_model_purposes.purpose = 'tool_building'
        "#,
        user_id.0,
        tool_id.0,
        change_request,
    )
    .execute(database)
    .await?;
    Ok(ToolChange::from_changed_rows(result.rows_affected()))
}

pub async fn cancel_change(
    database: &PgPool,
    user_id: UserId,
    tool_id: CustomToolId,
) -> sqlx::Result<ToolChange> {
    let result = sqlx::query!(
        r#"
        UPDATE custom_tools
        SET state = 'built', change_request = NULL, version = version + 1
        WHERE user_id = $1 AND id = $2 AND state = 'changing'
        "#,
        user_id.0,
        tool_id.0,
    )
    .execute(database)
    .await?;
    Ok(ToolChange::from_changed_rows(result.rows_affected()))
}

pub async fn restore_previous_content(
    database: &PgPool,
    user_id: UserId,
    tool_id: CustomToolId,
) -> sqlx::Result<ToolChange> {
    let mut transaction = database.begin().await?;
    let result = sqlx::query!(
        r#"
        UPDATE custom_tools
        SET
            name = previous_content ->> 'name',
            description = previous_content ->> 'description',
            code = previous_content ->> 'code',
            example_values = previous_content -> 'example_values',
            previous_content = NULL,
            change_request = NULL,
            state = 'built',
            version = version + 1
        WHERE
            user_id = $1
            AND id = $2
            AND state IN ('built', 'repaired')
            AND previous_content IS NOT NULL
        "#,
        user_id.0,
        tool_id.0,
    )
    .execute(&mut *transaction)
    .await?;
    if result.rows_affected() == 0 {
        return Ok(ToolChange::NotPossible);
    }
    sqlx::query!(
        "UPDATE custom_tool_uses SET has_failed = false WHERE user_id = $1 AND tool_id = $2",
        user_id.0,
        tool_id.0,
    )
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(ToolChange::Changed)
}

pub async fn remove_tool(
    database: &PgPool,
    user_id: UserId,
    tool_id: CustomToolId,
) -> sqlx::Result<ToolChange> {
    let mut transaction = database.begin().await?;
    sqlx::query!(
        r#"
        INSERT INTO dismissed_shared_tools (user_id, shared_tool_id)
        SELECT user_id, shared_tool_id
        FROM custom_tools
        WHERE user_id = $1 AND id = $2 AND shared_tool_id IS NOT NULL
        ON CONFLICT DO NOTHING
        "#,
        user_id.0,
        tool_id.0,
    )
    .execute(&mut *transaction)
    .await?;
    let result = sqlx::query!(
        "DELETE FROM custom_tools WHERE user_id = $1 AND id = $2",
        user_id.0,
        tool_id.0,
    )
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(ToolChange::from_changed_rows(result.rows_affected()))
}
