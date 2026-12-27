use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
};
use serde::{Deserialize, Serialize};

use super::authenticated_administrator::AuthenticatedAdministrator;
use crate::{
    custom_tools::{
        custom_tool::CustomToolId,
        shared_tool::{SharedTool, SharedToolId, delete_shared_tool, find_shared_tools},
        tool_review::{ReviewDecision, ReviewResult, WaitingTool, find_waiting_tools, review_tool},
    },
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Serialize)]
struct ManagedTools {
    waiting_tools: Vec<WaitingTool>,
    shared_tools: Vec<SharedTool>,
}

#[derive(Deserialize)]
struct ReviewRequest {
    version: i32,
    decision: ReviewDecision,
}

pub fn tool_administration_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/tools", get(show_tools))
        .route("/tools/{tool_id}/reviews", post(save_review))
        .route("/shared-tools/{shared_tool_id}", delete(remove_shared_tool))
}

async fn show_tools(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
) -> ApplicationResult<Json<ManagedTools>> {
    Ok(Json(ManagedTools {
        waiting_tools: find_waiting_tools(&state.database).await?,
        shared_tools: find_shared_tools(&state.database).await?,
    }))
}

async fn save_review(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path(tool_id): Path<CustomToolId>,
    Json(review): Json<ReviewRequest>,
) -> ApplicationResult<StatusCode> {
    match review_tool(&state.database, tool_id, review.version, review.decision).await? {
        ReviewResult::Saved => Ok(StatusCode::NO_CONTENT),
        ReviewResult::Outdated => Err(ApplicationError::InvalidInput(
            "This tool was changed, removed or reviewed in the meantime. Reload the page",
        )),
    }
}

async fn remove_shared_tool(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path(shared_tool_id): Path<SharedToolId>,
) -> ApplicationResult<StatusCode> {
    delete_shared_tool(&state.database, shared_tool_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
