use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, put},
};
use serde::Serialize;

use super::{
    connection::{LanguageModelConnection, LanguageModelConnectionSummary},
    connection_request::LanguageModelConnectionRequest,
    saved_connection::{
        ConnectionId, ConnectionSelection, SavedConnection, delete_connection, find_connection,
        find_connections, find_selected_connection, insert_connection, select_connection,
        update_connection,
    },
    web_search_selection::{
        find_web_search_connection_id, select_web_search_connection, stop_web_search,
    },
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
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
    claude_code: ClaudeCodeAccess,
}

#[derive(Serialize)]
struct IdentifiedConnection {
    id: ConnectionId,
    #[serde(flatten)]
    summary: LanguageModelConnectionSummary,
}

#[derive(Serialize)]
struct ConnectionReference {
    id: ConnectionId,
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
            "/language-models/{connection_id}/web-search",
            put(choose_web_search),
        )
        .route("/web-search", delete(turn_off_web_search))
}

async fn show_connections(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<LanguageModels>> {
    let user_id = authenticated_user.user_id;
    let encryption_key = &state.configuration.encryption_key;
    let connections = find_connections(&state.database, encryption_key, user_id).await?;
    let selected_connection =
        find_selected_connection(&state.database, encryption_key, user_id).await?;
    Ok(Json(LanguageModels {
        connections: connections
            .into_iter()
            .map(|saved_connection| IdentifiedConnection {
                id: saved_connection.id,
                summary: saved_connection.connection.into(),
            })
            .collect(),
        selected_id: selected_connection.map(|saved_connection| saved_connection.id),
        web_search_id: find_web_search_connection_id(&state.database, user_id).await?,
        claude_code: state.configuration.claude_code,
    }))
}

async fn add_connection(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(request): Json<LanguageModelConnectionRequest>,
) -> ApplicationResult<(StatusCode, Json<ConnectionReference>)> {
    let user_id = authenticated_user.user_id;
    let encryption_key = &state.configuration.encryption_key;
    let connection = request.apply_to(None)?;
    let id = insert_connection(&state.database, encryption_key, user_id, &connection).await?;
    select_connection(&state.database, user_id, id).await?;
    Ok((StatusCode::CREATED, Json(ConnectionReference { id })))
}

async fn change_connection(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(connection_id): Path<ConnectionId>,
    Json(request): Json<LanguageModelConnectionRequest>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    let encryption_key = &state.configuration.encryption_key;
    let previous = find_connection(&state.database, encryption_key, user_id, connection_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let changed = SavedConnection {
        id: connection_id,
        connection: request.apply_to(Some(previous.connection))?,
    };
    update_connection(&state.database, encryption_key, user_id, &changed).await?;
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

async fn choose_web_search(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(connection_id): Path<ConnectionId>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    let encryption_key = &state.configuration.encryption_key;
    let saved_connection = find_connection(&state.database, encryption_key, user_id, connection_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    if let LanguageModelConnection::Ollama { .. } = saved_connection.connection {
        return Err(ApplicationError::InvalidInput(
            "Ollama cannot search the web",
        ));
    }
    match select_web_search_connection(&state.database, user_id, connection_id).await? {
        ConnectionSelection::Selected => Ok(StatusCode::NO_CONTENT),
        ConnectionSelection::NotFound => Err(ApplicationError::NotFound),
    }
}

async fn turn_off_web_search(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<StatusCode> {
    stop_web_search(&state.database, authenticated_user.user_id).await?;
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
