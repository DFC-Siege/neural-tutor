pub mod routes;

use serde_json::Value;
use sqlx::PgPool;

use crate::{
    accounts::user::UserId,
    custom_tools::{crash::CustomToolUseId, custom_tool::CustomToolId, own_tool::ToolChange},
    privacy::private::Private,
    server::application_error::{ApplicationError, ApplicationResult},
};

const MAXIMUM_PROGRESS_BYTES: usize = 50_000;
const ESCAPED_NULL_CHARACTER: &str = "\\u0000";

pub enum ProgressPlace {
    Example(CustomToolId),
    Lesson(CustomToolUseId),
}

pub struct ToolProgress(Value);

impl ToolProgress {
    pub fn parse(progress: Value) -> ApplicationResult<Self> {
        let text = progress.to_string();
        if text.len() > MAXIMUM_PROGRESS_BYTES || text.contains(ESCAPED_NULL_CHARACTER) {
            return Err(ApplicationError::InvalidInput(
                "This progress is too large or contains text that cannot be saved",
            ));
        }
        Ok(Self(progress))
    }
}

pub async fn save_progress(
    database: &PgPool,
    user_id: UserId,
    place: ProgressPlace,
    ToolProgress(progress): ToolProgress,
) -> sqlx::Result<ToolChange> {
    let query = match place {
        ProgressPlace::Example(tool_id) => sqlx::query!(
            "UPDATE custom_tools SET progress = $3 WHERE user_id = $1 AND id = $2",
            user_id.0,
            tool_id.0,
            Private(progress) as _,
        ),
        ProgressPlace::Lesson(use_id) => sqlx::query!(
            r#"
            UPDATE custom_tool_uses
            SET progress = $3, progress_saved_at = now()
            WHERE user_id = $1 AND id = $2
            "#,
            user_id.0,
            use_id.0,
            Private(progress) as _,
        ),
    };
    let result = query.execute(database).await?;
    Ok(ToolChange::from_changed_rows(result.rows_affected()))
}

pub async fn start_over(
    database: &PgPool,
    user_id: UserId,
    place: ProgressPlace,
) -> sqlx::Result<ToolChange> {
    let query = match place {
        ProgressPlace::Example(tool_id) => sqlx::query!(
            "UPDATE custom_tools SET progress = NULL WHERE user_id = $1 AND id = $2",
            user_id.0,
            tool_id.0,
        ),
        ProgressPlace::Lesson(use_id) => sqlx::query!(
            r#"
            UPDATE custom_tool_uses
            SET progress = NULL, progress_saved_at = now(), has_failed = false
            WHERE user_id = $1 AND id = $2
            "#,
            user_id.0,
            use_id.0,
        ),
    };
    let result = query.execute(database).await?;
    Ok(ToolChange::from_changed_rows(result.rows_affected()))
}
