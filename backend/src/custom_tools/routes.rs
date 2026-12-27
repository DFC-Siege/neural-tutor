use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post, put},
};
use serde::{Deserialize, Serialize};

use super::{
    crash::{Crash, CustomToolUseId, record_crash},
    custom_tool::{CustomToolId, request_tool},
    offered_tool::{offer_tool, withdraw_tool},
    own_tool::{
        OwnTool, ToolChange, cancel_change, find_own_tools, remove_tool, request_change,
        restore_previous_content,
    },
    progress::routes::progress_routes,
    shared_tool::{
        SharedTool, SharedToolId, copy_shared_tool, find_addable_tool_ids, find_shared_tools,
    },
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

const MAXIMUM_MESSAGE_CHARACTERS: usize = 1_000;
const MAXIMUM_REQUEST_CHARACTERS: usize = 2_000;

#[derive(Serialize)]
struct ToolOverview {
    own_tools: Vec<OwnTool>,
    shared_tools: Vec<SharedTool>,
    addable_ids: Vec<SharedToolId>,
}

#[derive(Deserialize)]
struct CrashReport {
    version: i32,
    message: String,
}

#[derive(Deserialize)]
struct NewToolRequest {
    purpose: String,
}

#[derive(Serialize)]
struct ToolReference {
    tool_id: CustomToolId,
}

#[derive(Deserialize)]
struct ChangeRequest {
    request: String,
}

pub fn custom_tool_routes() -> Router<ApplicationState> {
    Router::new()
        .merge(progress_routes())
        .route("/custom-tools", get(show_tools).post(make_tool))
        .route("/custom-tools/{tool_id}", delete(remove_own_tool))
        .route(
            "/custom-tools/{tool_id}/changes",
            post(change_tool).delete(stop_change),
        )
        .route("/custom-tools/{tool_id}/restoration", post(restore_tool))
        .route(
            "/custom-tools/{tool_id}/offer",
            put(offer_own_tool).delete(withdraw_own_tool),
        )
        .route("/custom-tool-uses/{use_id}/crashes", post(report_crash))
        .route("/shared-tools/{shared_tool_id}/copies", post(add_tool))
}

async fn show_tools(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<ToolOverview>> {
    let user_id = authenticated_user.user_id;
    Ok(Json(ToolOverview {
        own_tools: find_own_tools(&state.database, user_id).await?,
        shared_tools: find_shared_tools(&state.database).await?,
        addable_ids: find_addable_tool_ids(&state.database, user_id).await?,
    }))
}

async fn make_tool(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(request): Json<NewToolRequest>,
) -> ApplicationResult<(StatusCode, Json<ToolReference>)> {
    let purpose = parse_request(&request.purpose).ok_or(ApplicationError::InvalidInput(
        "Describe the tool in at most 2000 characters",
    ))?;
    let mut database = state.database.acquire().await?;
    let tool_id = request_tool(&mut database, authenticated_user.user_id, purpose, &[])
        .await?
        .ok_or(ApplicationError::InvalidInput(
            "Choose a model under New tools in the settings first",
        ))?;
    Ok((StatusCode::CREATED, Json(ToolReference { tool_id })))
}

async fn remove_own_tool(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(tool_id): Path<CustomToolId>,
) -> ApplicationResult<StatusCode> {
    match remove_tool(&state.database, authenticated_user.user_id, tool_id).await? {
        ToolChange::Changed => Ok(StatusCode::NO_CONTENT),
        ToolChange::NotPossible => Err(ApplicationError::NotFound),
    }
}

async fn change_tool(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(tool_id): Path<CustomToolId>,
    Json(change): Json<ChangeRequest>,
) -> ApplicationResult<StatusCode> {
    let request = parse_request(&change.request).ok_or(ApplicationError::InvalidInput(
        "Describe the change in at most 2000 characters",
    ))?;
    match request_change(
        &state.database,
        authenticated_user.user_id,
        tool_id,
        request,
    )
    .await?
    {
        ToolChange::Changed => Ok(StatusCode::NO_CONTENT),
        ToolChange::NotPossible => Err(ApplicationError::InvalidInput(
            "Choose a model under New tools in the settings, and wait until the tool is ready",
        )),
    }
}

async fn stop_change(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(tool_id): Path<CustomToolId>,
) -> ApplicationResult<StatusCode> {
    match cancel_change(&state.database, authenticated_user.user_id, tool_id).await? {
        ToolChange::Changed => Ok(StatusCode::NO_CONTENT),
        ToolChange::NotPossible => Err(ApplicationError::NotFound),
    }
}

async fn restore_tool(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(tool_id): Path<CustomToolId>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    match restore_previous_content(&state.database, user_id, tool_id).await? {
        ToolChange::Changed => Ok(StatusCode::NO_CONTENT),
        ToolChange::NotPossible => Err(ApplicationError::NotFound),
    }
}

async fn offer_own_tool(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(tool_id): Path<CustomToolId>,
) -> ApplicationResult<StatusCode> {
    match offer_tool(&state.database, authenticated_user.user_id, tool_id).await? {
        ToolChange::Changed => Ok(StatusCode::NO_CONTENT),
        ToolChange::NotPossible => Err(ApplicationError::NotFound),
    }
}

async fn withdraw_own_tool(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(tool_id): Path<CustomToolId>,
) -> ApplicationResult<StatusCode> {
    withdraw_tool(&state.database, authenticated_user.user_id, tool_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn add_tool(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(shared_tool_id): Path<SharedToolId>,
) -> ApplicationResult<StatusCode> {
    let mut transaction = state.database.begin().await?;
    copy_shared_tool(&mut transaction, authenticated_user.user_id, shared_tool_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    transaction.commit().await?;
    Ok(StatusCode::CREATED)
}

async fn report_crash(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(use_id): Path<CustomToolUseId>,
    Json(report): Json<CrashReport>,
) -> ApplicationResult<StatusCode> {
    let message: String = report
        .message
        .chars()
        .filter(|character| *character != '\0')
        .take(MAXIMUM_MESSAGE_CHARACTERS)
        .collect();
    let crash = Crash {
        use_id,
        version: report.version,
        message: &message,
    };
    record_crash(&state.database, authenticated_user.user_id, crash).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn parse_request(request: &str) -> Option<&str> {
    let request = request.trim();
    let has_valid_length = (1..=MAXIMUM_REQUEST_CHARACTERS).contains(&request.chars().count());
    (has_valid_length && !request.contains('\0')).then_some(request)
}
