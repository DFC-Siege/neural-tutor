use sqlx::{PgPool, types::Json};

use super::{
    custom_tool::{CustomToolId, CustomToolState, ToolInput},
    tool_name::pick_free_name_of_user,
};
use crate::accounts::user::UserId;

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

pub struct ToolContent {
    pub name: String,
    pub description: String,
    pub code: String,
    pub example_values: Vec<String>,
}

pub async fn find_unfinished_tool(database: &PgPool) -> sqlx::Result<Option<UnfinishedTool>> {
    let row = sqlx::query!(
        r#"
        SELECT
            custom_tools.id AS "id: CustomToolId",
            custom_tools.user_id AS "user_id: UserId",
            custom_tools.purpose,
            custom_tools.version,
            inputs AS "inputs: Json<Vec<ToolInput>>",
            state AS "state: CustomToolState",
            coalesce(code, '') AS "code!",
            coalesce(crash_message, '') AS "crash_message!",
            coalesce(change_request, '') AS "change_request!"
        FROM custom_tools
        JOIN language_model_purposes
            ON language_model_purposes.user_id = custom_tools.user_id
            AND language_model_purposes.purpose = 'tool_building'
        WHERE
            state IN ('requested', 'crashed', 'changing')
            AND attempt_count < $1
            AND coalesce(paused_until < now(), true)
        ORDER BY attempt_count, created_at DESC
        LIMIT 1
        "#,
        MAXIMUM_ATTEMPTS,
    )
    .fetch_optional(database)
    .await?;
    Ok(row.map(|row| UnfinishedTool {
        id: row.id,
        user_id: row.user_id,
        version: row.version,
        purpose: row.purpose,
        inputs: row.inputs.0,
        work: match row.state {
            CustomToolState::Crashed => ToolWork::Repair {
                code: row.code,
                crash_message: row.crash_message,
            },
            CustomToolState::Changing => ToolWork::Change {
                code: row.code,
                request: row.change_request,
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
    let result = sqlx::query!(
        r#"
        UPDATE custom_tools
        SET
            state = $2,
            name = $3,
            description = $4,
            code = $5,
            example_values = $6,
            version = version + 1,
            previous_content = CASE state
                WHEN 'changing' THEN jsonb_build_object(
                    'name', name,
                    'description', description,
                    'code', code,
                    'example_values', example_values
                )
                ELSE previous_content
            END,
            change_request = CASE state WHEN 'changing' THEN NULL ELSE change_request END
        WHERE id = $1 AND state IN ('requested', 'crashed', 'changing') AND version = $7
        "#,
        tool.id.0,
        state as CustomToolState,
        name,
        content.description,
        content.code,
        Json(&content.example_values) as _,
        tool.version,
    )
    .execute(&mut *transaction)
    .await?;
    if result.rows_affected() == 0 {
        return Ok(());
    }
    sqlx::query!(
        "UPDATE custom_tool_uses SET has_failed = false WHERE tool_id = $1",
        tool.id.0,
    )
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(())
}
