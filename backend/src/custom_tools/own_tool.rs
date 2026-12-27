use serde::Serialize;
use serde_json::Value;
use sqlx::PgPool;

use super::{
    custom_tool::{
        BuilderChoice, CustomToolId, CustomToolState, ToolAvailability, ToolInput, UsableTool,
        fill_inputs,
    },
    tool_content::ToolContent,
};
use crate::{accounts::user::UserId, privacy::private::Private};

#[derive(Serialize)]
pub struct OwnTool {
    id: CustomToolId,
    purpose: String,
    lesson_count: i64,
    sharing: ToolSharing,
    can_be_restored: bool,
    failed_change: Option<String>,
    progress: Option<Value>,
    tool: ToolAvailability,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum ToolSharing {
    Private,
    Offered,
    Shared,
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
            custom_tools.id AS "id: CustomToolId",
            custom_tools.purpose AS "purpose: Private<String>",
            state AS "state: CustomToolState",
            version,
            custom_tools.name AS "name: Private<String>",
            custom_tools.code AS "code: Private<String>",
            custom_tools.inputs AS "inputs: Private<Vec<ToolInput>>",
            custom_tools.example_values AS "example_values: Private<Vec<String>>",
            change_request AS "change_request: Private<String>",
            progress AS "progress: Private<Value>",
            previous_content IS NOT NULL AS "can_be_restored!",
            shared_tools.code AS "shared_code?",
            EXISTS (
                SELECT FROM offered_tools WHERE tool_id = custom_tools.id
            ) AS "is_offered!",
            (
                SELECT count(DISTINCT inquiry_id) FROM custom_tool_uses
                WHERE tool_id = custom_tools.id
            ) AS "lesson_count!",
            EXISTS (
                SELECT FROM language_model_purposes
                WHERE user_id = $1 AND language_model_purposes.purpose = 'tool_building'
            ) AS "has_builder!"
        FROM custom_tools
        LEFT JOIN shared_tools ON shared_tools.id = custom_tools.shared_tool_id
        WHERE user_id = $1
        ORDER BY custom_tools.created_at DESC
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
            let code = row.code.map(String::from).unwrap_or_default();
            let sharing = match (row.is_offered, row.shared_code) {
                (true, _) => ToolSharing::Offered,
                (false, Some(shared_code)) if shared_code == code => ToolSharing::Shared,
                _ => ToolSharing::Private,
            };
            let usable_tool = UsableTool {
                version: row.version,
                name: row.name.map(String::from).unwrap_or_default(),
                code,
                inputs: fill_inputs(row.inputs.0, row.example_values.0),
            };
            OwnTool {
                id: row.id,
                purpose: row.purpose.0,
                lesson_count: row.lesson_count,
                sharing,
                can_be_restored: row.can_be_restored,
                failed_change: row
                    .change_request
                    .filter(|_| row.state != CustomToolState::Changing)
                    .map(String::from),
                progress: row.progress.map(Value::from),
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
        Private(change_request) as _,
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
    let previous_content = sqlx::query_scalar!(
        r#"
        SELECT previous_content AS "previous_content!: Private<ToolContent>"
        FROM custom_tools
        WHERE
            user_id = $1
            AND id = $2
            AND state IN ('built', 'repaired')
            AND previous_content IS NOT NULL
        FOR UPDATE
        "#,
        user_id.0,
        tool_id.0,
    )
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(Private(content)) = previous_content else {
        return Ok(ToolChange::NotPossible);
    };
    sqlx::query!(
        r#"
        UPDATE custom_tools
        SET
            name = $2,
            description = $3,
            code = $4,
            example_values = $5,
            previous_content = NULL,
            change_request = NULL,
            state = 'built',
            version = version + 1
        WHERE id = $1
        "#,
        tool_id.0,
        Private(content.name) as _,
        Private(content.description) as _,
        Private(content.code) as _,
        Private(content.example_values) as _,
    )
    .execute(&mut *transaction)
    .await?;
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
