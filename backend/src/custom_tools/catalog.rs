use sqlx::{PgConnection, PgExecutor, types::Json};

use super::{
    custom_tool::{CustomToolId, ToolInput},
    shared_tool::SharedToolId,
};
use crate::accounts::user::UserId;

const MAXIMUM_TOOLS_IN_CATALOG: i64 = 50;

pub struct CatalogTool {
    pub source: CatalogSource,
    pub name: String,
    pub description: String,
    pub inputs: Vec<ToolInput>,
}

#[derive(Clone, Copy)]
pub enum CatalogSource {
    Own(CustomToolId),
    Shared(SharedToolId),
}

pub async fn find_catalog(
    database: &mut PgConnection,
    user_id: UserId,
) -> sqlx::Result<Vec<CatalogTool>> {
    let mut catalog = find_own_tools(&mut *database, user_id).await?;
    catalog.extend(find_unused_shared_tools(database, user_id).await?);
    Ok(catalog)
}

async fn find_own_tools(
    database: impl PgExecutor<'_>,
    user_id: UserId,
) -> sqlx::Result<Vec<CatalogTool>> {
    let rows = sqlx::query!(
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
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| CatalogTool {
            source: CatalogSource::Own(row.id),
            name: row.name,
            description: row.description,
            inputs: row.inputs.0,
        })
        .collect())
}

async fn find_unused_shared_tools(
    database: impl PgExecutor<'_>,
    user_id: UserId,
) -> sqlx::Result<Vec<CatalogTool>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            id AS "id: SharedToolId",
            name,
            description,
            inputs AS "inputs: Json<Vec<ToolInput>>"
        FROM shared_tools
        WHERE
            NOT EXISTS (
                SELECT FROM custom_tools
                WHERE
                    user_id = $1
                    AND (shared_tool_id = shared_tools.id OR custom_tools.name = shared_tools.name)
            )
            AND NOT EXISTS (
                SELECT FROM dismissed_shared_tools
                WHERE user_id = $1 AND shared_tool_id = shared_tools.id
            )
        ORDER BY created_at DESC
        LIMIT $2
        "#,
        user_id.0,
        MAXIMUM_TOOLS_IN_CATALOG,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| CatalogTool {
            source: CatalogSource::Shared(row.id),
            name: row.name,
            description: row.description,
            inputs: row.inputs.0,
        })
        .collect())
}
