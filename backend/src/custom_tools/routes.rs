use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::post,
};
use serde::Deserialize;

use super::custom_tool::{CustomToolUseId, UsableRevision, record_crash};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

const MAXIMUM_MESSAGE_CHARACTERS: usize = 1_000;

#[derive(Deserialize)]
struct CrashReport {
    revision: UsableRevision,
    message: String,
}

pub fn custom_tool_routes() -> Router<ApplicationState> {
    Router::new().route("/custom-tool-uses/{use_id}/crashes", post(report_crash))
}

async fn report_crash(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(use_id): Path<CustomToolUseId>,
    Json(report): Json<CrashReport>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    let message: String = report
        .message
        .chars()
        .filter(|character| *character != '\0')
        .take(MAXIMUM_MESSAGE_CHARACTERS)
        .collect();
    record_crash(&state.database, user_id, use_id, report.revision, &message).await?;
    Ok(StatusCode::NO_CONTENT)
}
