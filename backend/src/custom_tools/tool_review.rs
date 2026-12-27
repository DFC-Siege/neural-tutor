use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool, types::Json};
use uuid::Uuid;

use super::{
    custom_tool::{CustomToolId, FilledInput, ToolInput, fill_inputs},
    shared_tool::SharedToolId,
    tool_name::pick_free_shared_name,
};

const MAXIMUM_WAITING_TOOLS: i64 = 100;

#[derive(Serialize)]
pub struct WaitingTool {
    id: CustomToolId,
    version: i32,
    name: String,
    description: String,
    code: String,
    inputs: Vec<FilledInput>,
    original_id: Option<SharedToolId>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    AddShared,
    ReplaceOriginal,
    KeepPrivate,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReviewResult {
    Saved,
    Outdated,
}

pub async fn find_waiting_tools(database: &PgPool) -> sqlx::Result<Vec<WaitingTool>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            id AS "id: CustomToolId",
            version,
            name AS "name!",
            description AS "description!",
            code AS "code!",
            inputs AS "inputs: Json<Vec<ToolInput>>",
            example_values AS "example_values: Json<Vec<String>>",
            shared_tool_id AS "original_id: SharedToolId"
        FROM custom_tools
        WHERE
            state IN ('built', 'repaired')
            AND reviewed_version IS DISTINCT FROM version
            AND NOT EXISTS (
                SELECT FROM custom_tool_uses WHERE tool_id = custom_tools.id AND has_failed
            )
        ORDER BY created_at
        LIMIT $1
        "#,
        MAXIMUM_WAITING_TOOLS,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| WaitingTool {
            id: row.id,
            version: row.version,
            name: row.name,
            description: row.description,
            code: row.code,
            inputs: fill_inputs(row.inputs.0, row.example_values.0),
            original_id: row.original_id,
        })
        .collect())
}

pub async fn review_tool(
    database: &PgPool,
    tool_id: CustomToolId,
    version: i32,
    decision: ReviewDecision,
) -> sqlx::Result<ReviewResult> {
    let mut transaction = database.begin().await?;
    let result = sqlx::query!(
        r#"
        UPDATE custom_tools
        SET reviewed_version = version
        WHERE
            id = $1
            AND version = $2
            AND state IN ('built', 'repaired')
            AND reviewed_version IS DISTINCT FROM version
        "#,
        tool_id.0,
        version,
    )
    .execute(&mut *transaction)
    .await?;
    if result.rows_affected() == 0 {
        return Ok(ReviewResult::Outdated);
    }
    let review_result = match decision {
        ReviewDecision::AddShared => add_shared_tool(&mut transaction, tool_id).await?,
        ReviewDecision::ReplaceOriginal => replace_original(&mut transaction, tool_id).await?,
        ReviewDecision::KeepPrivate => ReviewResult::Saved,
    };
    if review_result == ReviewResult::Saved {
        transaction.commit().await?;
    }
    Ok(review_result)
}

async fn add_shared_tool(
    database: &mut PgConnection,
    tool_id: CustomToolId,
) -> sqlx::Result<ReviewResult> {
    let own_name = sqlx::query_scalar!(
        r#"SELECT name AS "name!" FROM custom_tools WHERE id = $1"#,
        tool_id.0,
    )
    .fetch_one(&mut *database)
    .await?;
    let name = pick_free_shared_name(database, &own_name).await?;
    let shared_tool_id = SharedToolId(Uuid::now_v7());
    sqlx::query!(
        r#"
        INSERT INTO shared_tools (id, name, description, inputs, example_values, code)
        SELECT $1, $3, description, inputs, example_values, code
        FROM custom_tools
        WHERE id = $2
        "#,
        shared_tool_id.0,
        tool_id.0,
        name,
    )
    .execute(&mut *database)
    .await?;
    sqlx::query!(
        "UPDATE custom_tools SET shared_tool_id = $2 WHERE id = $1",
        tool_id.0,
        shared_tool_id.0,
    )
    .execute(database)
    .await?;
    Ok(ReviewResult::Saved)
}

async fn replace_original(
    database: &mut PgConnection,
    tool_id: CustomToolId,
) -> sqlx::Result<ReviewResult> {
    let result = sqlx::query!(
        r#"
        UPDATE shared_tools
        SET
            description = custom_tools.description,
            inputs = custom_tools.inputs,
            example_values = custom_tools.example_values,
            code = custom_tools.code
        FROM custom_tools
        WHERE custom_tools.id = $1 AND shared_tools.id = custom_tools.shared_tool_id
        "#,
        tool_id.0,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => ReviewResult::Outdated,
        _ => ReviewResult::Saved,
    })
}
