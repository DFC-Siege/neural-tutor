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

struct OfferedTool {
    name: String,
    description: String,
    code: String,
    inputs: Json<Vec<ToolInput>>,
    example_values: Json<Vec<String>>,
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
            offered_tools.tool_id AS "id: CustomToolId",
            offered_tools.version,
            offered_tools.name,
            offered_tools.description,
            offered_tools.code,
            offered_tools.inputs AS "inputs: Json<Vec<ToolInput>>",
            offered_tools.example_values AS "example_values: Json<Vec<String>>",
            custom_tools.shared_tool_id AS "original_id: SharedToolId"
        FROM offered_tools
        JOIN custom_tools ON custom_tools.id = offered_tools.tool_id
        ORDER BY offered_at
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
    let offer = sqlx::query_as!(
        OfferedTool,
        r#"
        DELETE FROM offered_tools
        WHERE tool_id = $1 AND version = $2
        RETURNING
            name,
            description,
            code,
            inputs AS "inputs: Json<Vec<ToolInput>>",
            example_values AS "example_values: Json<Vec<String>>"
        "#,
        tool_id.0,
        version,
    )
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(offer) = offer else {
        return Ok(ReviewResult::Outdated);
    };
    let review_result = match decision {
        ReviewDecision::AddShared => add_shared_tool(&mut transaction, tool_id, offer).await?,
        ReviewDecision::ReplaceOriginal => {
            replace_original(&mut transaction, tool_id, offer).await?
        }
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
    offer: OfferedTool,
) -> sqlx::Result<ReviewResult> {
    let name = pick_free_shared_name(database, &offer.name).await?;
    let shared_tool_id = SharedToolId(Uuid::now_v7());
    sqlx::query!(
        r#"
        INSERT INTO shared_tools (id, name, description, inputs, example_values, code)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
        shared_tool_id.0,
        name,
        offer.description,
        offer.inputs as _,
        offer.example_values as _,
        offer.code,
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
    offer: OfferedTool,
) -> sqlx::Result<ReviewResult> {
    let result = sqlx::query!(
        r#"
        UPDATE shared_tools
        SET description = $2, inputs = $3, example_values = $4, code = $5
        FROM custom_tools
        WHERE custom_tools.id = $1 AND shared_tools.id = custom_tools.shared_tool_id
        "#,
        tool_id.0,
        offer.description,
        offer.inputs as _,
        offer.example_values as _,
        offer.code,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => ReviewResult::Outdated,
        _ => ReviewResult::Saved,
    })
}
