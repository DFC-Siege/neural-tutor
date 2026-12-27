use sqlx::{PgPool, types::Json};

use super::{
    custom_tool::{CustomToolId, ToolInput},
    own_tool::ToolChange,
};
use crate::{accounts::user::UserId, privacy::private::Private};

pub async fn offer_tool(
    database: &PgPool,
    user_id: UserId,
    tool_id: CustomToolId,
) -> sqlx::Result<ToolChange> {
    let tool = sqlx::query!(
        r#"
        SELECT
            version,
            name AS "name!: Private<String>",
            description AS "description!: Private<String>",
            code AS "code!: Private<String>",
            inputs AS "inputs: Private<Vec<ToolInput>>",
            example_values AS "example_values: Private<Vec<String>>"
        FROM custom_tools
        WHERE user_id = $1 AND id = $2 AND state IN ('built', 'repaired')
        "#,
        user_id.0,
        tool_id.0,
    )
    .fetch_optional(database)
    .await?;
    let Some(tool) = tool else {
        return Ok(ToolChange::NotPossible);
    };
    sqlx::query!(
        r#"
        INSERT INTO offered_tools (tool_id, version, name, description, inputs, example_values, code)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (tool_id) DO UPDATE SET
            version = excluded.version,
            name = excluded.name,
            description = excluded.description,
            inputs = excluded.inputs,
            example_values = excluded.example_values,
            code = excluded.code,
            offered_at = now()
        "#,
        tool_id.0,
        tool.version,
        tool.name.0,
        tool.description.0,
        Json(tool.inputs.0) as _,
        Json(tool.example_values.0) as _,
        tool.code.0,
    )
    .execute(database)
    .await?;
    Ok(ToolChange::Changed)
}

pub async fn withdraw_tool(
    database: &PgPool,
    user_id: UserId,
    tool_id: CustomToolId,
) -> sqlx::Result<ToolChange> {
    let result = sqlx::query!(
        r#"
        DELETE FROM offered_tools
        USING custom_tools
        WHERE
            custom_tools.id = offered_tools.tool_id
            AND custom_tools.user_id = $1
            AND custom_tools.id = $2
        "#,
        user_id.0,
        tool_id.0,
    )
    .execute(database)
    .await?;
    Ok(ToolChange::from_changed_rows(result.rows_affected()))
}
