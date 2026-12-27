use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, put},
};
use serde::Serialize;

use super::{
    connection::{LanguageModelConnection, ModelName},
    display_name::DisplayName,
    model_choice::{ModelChoice, ModelChoiceSummary, NamedModelRequest},
    model_purpose::{ModelPurpose, clear_purpose, find_connection_id_for, select_connection_for},
    saved_connection::{
        ConnectionId, ConnectionSelection, SavedConnection, delete_connection, find_connection,
        find_connections, find_selected_connection, insert_connection, select_connection,
        update_connection,
    },
    shared_model::access::{AvailableSharedModel, find_available_shared_model},
};
use crate::{
    accounts::{authenticated_user::AuthenticatedUser, user::UserId},
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
        configuration::ClaudeCodeAccess,
    },
};

#[derive(Serialize)]
struct LanguageModels {
    connections: Vec<IdentifiedConnection>,
    selected_id: Option<ConnectionId>,
    web_search_id: Option<ConnectionId>,
    lesson_review_id: Option<ConnectionId>,
    tool_building_id: Option<ConnectionId>,
    claude_code: ClaudeCodeAccess,
    shared_model: Option<SharedModelSummary>,
}

#[derive(Serialize)]
struct SharedModelSummary {
    name: Option<DisplayName>,
    model_name: ModelName,
    monthly_request_limit: i32,
    used_request_count: i32,
}

#[derive(Serialize)]
struct IdentifiedConnection {
    id: ConnectionId,
    name: Option<DisplayName>,
    #[serde(flatten)]
    summary: ModelChoiceSummary,
}

#[derive(Serialize)]
struct ConnectionReference {
    id: ConnectionId,
}

impl From<AvailableSharedModel> for SharedModelSummary {
    fn from(shared_model: AvailableSharedModel) -> Self {
        Self {
            name: shared_model.model.name,
            model_name: shared_model.model.connection.into_model_name(),
            monthly_request_limit: shared_model.model.monthly_request_limit,
            used_request_count: shared_model.used_request_count,
        }
    }
}

pub fn language_model_routes() -> Router<ApplicationState> {
    Router::new()
        .route(
            "/language-models",
            get(show_connections).post(add_connection),
        )
        .route(
            "/language-models/{connection_id}",
            put(change_connection).delete(remove_connection),
        )
        .route(
            "/language-models/{connection_id}/selection",
            put(choose_connection),
        )
        .route(
            "/language-models/{connection_id}/purposes/{purpose}",
            put(choose_connection_for),
        )
        .route("/language-model-purposes/{purpose}", delete(stop_purpose))
}

async fn show_connections(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<LanguageModels>> {
    let user_id = authenticated_user.user_id;
    let connections = find_connections(&state.database, user_id).await?;
    let selected_connection = find_selected_connection(&state.database, user_id).await?;
    Ok(Json(LanguageModels {
        connections: connections
            .into_iter()
            .map(|saved_connection| IdentifiedConnection {
                id: saved_connection.id,
                name: saved_connection.model.name,
                summary: saved_connection.model.choice.into(),
            })
            .collect(),
        selected_id: selected_connection.map(|saved_connection| saved_connection.id),
        web_search_id: find_connection_id_for(&state.database, user_id, ModelPurpose::WebSearch)
            .await?,
        lesson_review_id: find_connection_id_for(
            &state.database,
            user_id,
            ModelPurpose::LessonReview,
        )
        .await?,
        tool_building_id: find_connection_id_for(
            &state.database,
            user_id,
            ModelPurpose::ToolBuilding,
        )
        .await?,
        claude_code: state.configuration.claude_code,
        shared_model: find_available_shared_model(&state.database, user_id)
            .await?
            .map(SharedModelSummary::from),
    }))
}

async fn add_connection(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(request): Json<NamedModelRequest>,
) -> ApplicationResult<(StatusCode, Json<ConnectionReference>)> {
    let user_id = authenticated_user.user_id;
    let model = request.apply_to(None)?;
    require_availability(&state, user_id, &model.choice).await?;
    let id = insert_connection(&state.database, user_id, &model).await?;
    select_connection(&state.database, user_id, id).await?;
    Ok((StatusCode::CREATED, Json(ConnectionReference { id })))
}

async fn require_availability(
    state: &ApplicationState,
    user_id: UserId,
    choice: &ModelChoice,
) -> ApplicationResult<()> {
    if let ModelChoice::Shared(_) = choice {
        find_available_shared_model(&state.database, user_id)
            .await?
            .ok_or(ApplicationError::SharedModelUnavailable)?;
    }
    Ok(())
}

async fn change_connection(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(connection_id): Path<ConnectionId>,
    Json(request): Json<NamedModelRequest>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    let previous = find_connection(&state.database, user_id, connection_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let changed = SavedConnection {
        id: connection_id,
        model: request.apply_to(Some(previous.model))?,
    };
    require_availability(&state, user_id, &changed.model.choice).await?;
    update_connection(&state.database, user_id, &changed).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn choose_connection(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(connection_id): Path<ConnectionId>,
) -> ApplicationResult<StatusCode> {
    match select_connection(&state.database, authenticated_user.user_id, connection_id).await? {
        ConnectionSelection::Selected => Ok(StatusCode::NO_CONTENT),
        ConnectionSelection::NotFound => Err(ApplicationError::NotFound),
    }
}

async fn choose_connection_for(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path((connection_id, purpose)): Path<(ConnectionId, ModelPurpose)>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    let saved_connection = find_connection(&state.database, user_id, connection_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    if let (ModelPurpose::WebSearch, ModelChoice::Own(LanguageModelConnection::Ollama { .. })) =
        (purpose, saved_connection.model.choice)
    {
        return Err(ApplicationError::InvalidInput(
            "Ollama cannot search the web",
        ));
    }
    match select_connection_for(&state.database, user_id, purpose, connection_id).await? {
        ConnectionSelection::Selected => Ok(StatusCode::NO_CONTENT),
        ConnectionSelection::NotFound => Err(ApplicationError::NotFound),
    }
}

async fn stop_purpose(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(purpose): Path<ModelPurpose>,
) -> ApplicationResult<StatusCode> {
    clear_purpose(&state.database, authenticated_user.user_id, purpose).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_connection(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(connection_id): Path<ConnectionId>,
) -> ApplicationResult<StatusCode> {
    delete_connection(&state.database, authenticated_user.user_id, connection_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
