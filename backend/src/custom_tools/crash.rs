use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{accounts::user::UserId, privacy::private::Private};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct CustomToolUseId(pub Uuid);

pub struct Crash<'a> {
    pub use_id: CustomToolUseId,
    pub version: i32,
    pub message: &'a str,
}

pub async fn record_crash(
    database: &PgPool,
    user_id: UserId,
    crash: Crash<'_>,
) -> sqlx::Result<()> {
    stop_use_of_repaired_tool(database, user_id, &crash).await?;
    request_repair(database, user_id, &crash).await
}

async fn request_repair(database: &PgPool, user_id: UserId, crash: &Crash<'_>) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        UPDATE custom_tools
        SET state = 'crashed', crash_message = $4, attempt_count = 0
        FROM custom_tool_uses
        WHERE
            custom_tool_uses.user_id = $1
            AND custom_tool_uses.id = $2
            AND custom_tools.id = custom_tool_uses.tool_id
            AND custom_tools.version = $3
            AND custom_tools.state = 'built'
        "#,
        user_id.0,
        crash.use_id.0,
        crash.version,
        Private(crash.message) as _,
    )
    .execute(database)
    .await?;
    Ok(())
}

async fn stop_use_of_repaired_tool(
    database: &PgPool,
    user_id: UserId,
    crash: &Crash<'_>,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        UPDATE custom_tool_uses
        SET has_failed = true
        FROM custom_tools
        WHERE
            custom_tool_uses.user_id = $1
            AND custom_tool_uses.id = $2
            AND custom_tools.id = custom_tool_uses.tool_id
            AND custom_tools.version = $3
            AND custom_tools.state = 'repaired'
        "#,
        user_id.0,
        crash.use_id.0,
        crash.version,
    )
    .execute(database)
    .await?;
    Ok(())
}
