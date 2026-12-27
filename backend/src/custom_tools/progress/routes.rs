use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::put,
};
use serde::Deserialize;
use serde_json::Value;

use super::{ProgressPlace, ToolProgress, save_progress, start_over};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    custom_tools::{crash::CustomToolUseId, custom_tool::CustomToolId, own_tool::ToolChange},
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Deserialize)]
struct SavedProgress {
    progress: Value,
}

pub fn progress_routes() -> Router<ApplicationState> {
    Router::new()
        .route(
            "/custom-tools/{tool_id}/progress",
            put(save_in_example).delete(clear_example),
        )
        .route(
            "/custom-tool-uses/{use_id}/progress",
            put(save_in_lesson).delete(clear_lesson),
        )
}

async fn save_in_example(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(tool_id): Path<CustomToolId>,
    Json(saved): Json<SavedProgress>,
) -> ApplicationResult<StatusCode> {
    let progress = ToolProgress::parse(saved.progress)?;
    let place = ProgressPlace::Example(tool_id);
    describe_change(
        save_progress(&state.database, authenticated_user.user_id, place, progress).await?,
    )
}

async fn save_in_lesson(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(use_id): Path<CustomToolUseId>,
    Json(saved): Json<SavedProgress>,
) -> ApplicationResult<StatusCode> {
    let progress = ToolProgress::parse(saved.progress)?;
    let place = ProgressPlace::Lesson(use_id);
    describe_change(
        save_progress(&state.database, authenticated_user.user_id, place, progress).await?,
    )
}

async fn clear_example(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(tool_id): Path<CustomToolId>,
) -> ApplicationResult<StatusCode> {
    let place = ProgressPlace::Example(tool_id);
    describe_change(start_over(&state.database, authenticated_user.user_id, place).await?)
}

async fn clear_lesson(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(use_id): Path<CustomToolUseId>,
) -> ApplicationResult<StatusCode> {
    let place = ProgressPlace::Lesson(use_id);
    describe_change(start_over(&state.database, authenticated_user.user_id, place).await?)
}

fn describe_change(change: ToolChange) -> ApplicationResult<StatusCode> {
    match change {
        ToolChange::Changed => Ok(StatusCode::NO_CONTENT),
        ToolChange::NotPossible => Err(ApplicationError::NotFound),
    }
}
