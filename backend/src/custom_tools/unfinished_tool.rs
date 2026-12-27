use sqlx::{PgPool, types::Json};

use super::custom_tool::{CustomToolId, CustomToolState, ToolInput};
use crate::accounts::user::UserId;

const MAXIMUM_ATTEMPTS: i32 = 3;

pub struct UnfinishedTool {
    pub id: CustomToolId,
    pub user_id: UserId,
    pub purpose: String,
    pub inputs: Vec<ToolInput>,
    pub work: ToolWork,
}

pub enum ToolWork {
    Build,
    Repair { code: String, crash_message: String },
}

pub struct ToolContent {
    pub name: String,
    pub description: String,
    pub code: String,
}

pub async fn find_unfinished_tool(database: &PgPool) -> sqlx::Result<Option<UnfinishedTool>> {
    let row = sqlx::query!(
        r#"
        SELECT
            custom_tools.id AS "id: CustomToolId",
            custom_tools.user_id AS "user_id: UserId",
            custom_tools.purpose,
            inputs AS "inputs: Json<Vec<ToolInput>>",
            code,
            crash_message
        FROM custom_tools
        JOIN language_model_purposes
            ON language_model_purposes.user_id = custom_tools.user_id
            AND language_model_purposes.purpose = 'tool_building'
        WHERE
            state IN ('requested', 'crashed')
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
        purpose: row.purpose,
        inputs: row.inputs.0,
        work: match (row.code, row.crash_message) {
            (Some(code), Some(crash_message)) => ToolWork::Repair {
                code,
                crash_message,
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
            ELSE 'broken'::custom_tool_state
        END
        WHERE state IN ('requested', 'crashed') AND attempt_count >= $1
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
    let state = match tool.work {
        ToolWork::Build => CustomToolState::Built,
        ToolWork::Repair { .. } => CustomToolState::Repaired,
    };
    sqlx::query!(
        r#"
        UPDATE custom_tools
        SET
            state = $2,
            name = CASE
                WHEN EXISTS (
                    SELECT FROM custom_tools AS other_tools
                    WHERE
                        other_tools.user_id = custom_tools.user_id
                        AND other_tools.id <> custom_tools.id
                        AND other_tools.name = $3
                )
                THEN format(
                    '%s %s',
                    $3::text,
                    (
                        SELECT count(*) FROM custom_tools AS all_tools
                        WHERE all_tools.user_id = custom_tools.user_id
                    )
                )
                ELSE $3
            END,
            description = $4,
            code = $5
        WHERE id = $1
        "#,
        tool.id.0,
        state as CustomToolState,
        content.name,
        content.description,
        content.code,
    )
    .execute(database)
    .await?;
    Ok(())
}
