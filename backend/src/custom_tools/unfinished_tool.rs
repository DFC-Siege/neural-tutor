use sqlx::PgPool;

use super::{
    custom_tool::{CustomToolId, CustomToolState, ToolInput},
    tool_content::ToolContent,
    tool_name::pick_free_name_of_user,
};
use crate::{accounts::user::UserId, privacy::private::Private};

const MAXIMUM_ATTEMPTS: i32 = 3;

pub struct UnfinishedTool {
    pub id: CustomToolId,
    pub user_id: UserId,
    pub version: i32,
    pub purpose: String,
    pub inputs: Vec<ToolInput>,
    pub work: ToolWork,
}

pub enum ToolWork {
    Build,
    Repair { code: String, crash_message: String },
    Change { code: String, request: String },
}

pub async fn find_unfinished_tool(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Option<UnfinishedTool>> {
    let row = sqlx::query!(
        r#"
        SELECT
            custom_tools.id AS "id: CustomToolId",
            custom_tools.user_id AS "user_id: UserId",
            custom_tools.purpose AS "purpose: Private<String>",
            custom_tools.version,
            inputs AS "inputs: Private<Vec<ToolInput>>",
            state AS "state: CustomToolState",
            code AS "code: Private<String>",
            crash_message AS "crash_message: Private<String>",
            change_request AS "change_request: Private<String>"
        FROM custom_tools
        JOIN language_model_purposes
            ON language_model_purposes.user_id = custom_tools.user_id
            AND language_model_purposes.purpose = 'tool_building'
        WHERE
            custom_tools.user_id = $2
            AND state IN ('requested', 'crashed', 'changing')
            AND attempt_count < $1
            AND coalesce(paused_until < now(), true)
        ORDER BY attempt_count, created_at DESC
        LIMIT 1
        "#,
        MAXIMUM_ATTEMPTS,
        user_id.0,
    )
    .fetch_optional(database)
    .await?;
    Ok(row.map(|row| UnfinishedTool {
        id: row.id,
        user_id: row.user_id,
        version: row.version,
        purpose: row.purpose.0,
        inputs: row.inputs.0,
        work: match row.state {
            CustomToolState::Crashed => ToolWork::Repair {
                code: open_text(row.code),
                crash_message: open_text(row.crash_message),
            },
            CustomToolState::Changing => ToolWork::Change {
                code: open_text(row.code),
                request: open_text(row.change_request),
            },
            _ => ToolWork::Build,
        },
    }))
}

pub async fn record_attempt(database: &PgPool, tool_id: CustomToolId) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE custom_tools SET attempt_count = attempt_count + 1 WHERE id = $1",
        tool_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn give_up_on_exhausted_tools(database: &PgPool) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        UPDATE custom_tools
        SET state = CASE state
            WHEN 'crashed' THEN 'repaired'::custom_tool_state
            WHEN 'changing' THEN 'built'::custom_tool_state
            ELSE 'broken'::custom_tool_state
        END
        WHERE state IN ('requested', 'crashed', 'changing') AND attempt_count >= $1
        "#,
        MAXIMUM_ATTEMPTS,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn save_content(
    database: &PgPool,
    tool: &UnfinishedTool,
    content: &ToolContent,
) -> sqlx::Result<()> {
    let mut transaction = database.begin().await?;
    let name =
        pick_free_name_of_user(&mut transaction, tool.user_id, tool.id, &content.name).await?;
    let state = match tool.work {
        ToolWork::Build | ToolWork::Change { .. } => CustomToolState::Built,
        ToolWork::Repair { .. } => CustomToolState::Repaired,
    };
    let current_tool = sqlx::query!(
        r#"
        SELECT
            state AS "state: CustomToolState",
            name AS "name: Private<String>",
            description AS "description: Private<String>",
            code AS "code: Private<String>",
            example_values AS "example_values: Private<Vec<String>>",
            previous_content AS "previous_content: Private<ToolContent>"
        FROM custom_tools
        WHERE id = $1 AND state IN ('requested', 'crashed', 'changing') AND version = $2
        FOR UPDATE
        "#,
        tool.id.0,
        tool.version,
    )
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(current_tool) = current_tool else {
        return Ok(());
    };
    let previous_content = match current_tool.state {
        CustomToolState::Changing => Some(Private(ToolContent {
            name: open_text(current_tool.name),
            description: open_text(current_tool.description),
            code: open_text(current_tool.code),
            example_values: current_tool.example_values.0,
        })),
        _ => current_tool.previous_content,
    };
    sqlx::query!(
        r#"
        UPDATE custom_tools
        SET
            state = $2,
            name = $3,
            description = $4,
            code = $5,
            example_values = $6,
            previous_content = $7,
            version = version + 1,
            change_request = CASE state WHEN 'changing' THEN NULL ELSE change_request END
        WHERE id = $1
        "#,
        tool.id.0,
        state as CustomToolState,
        Private(name) as _,
        Private(&content.description) as _,
        Private(&content.code) as _,
        Private(&content.example_values) as _,
        previous_content as _,
    )
    .execute(&mut *transaction)
    .await?;
    sqlx::query!(
        "UPDATE custom_tool_uses SET has_failed = false WHERE tool_id = $1",
        tool.id.0,
    )
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(())
}

fn open_text(text: Option<Private<String>>) -> String {
    text.map(String::from).unwrap_or_default()
}
