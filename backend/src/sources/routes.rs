use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get},
};

use super::{
    source::{Source, SourceId, find_sources_of_subject, unlink_source_from_subject},
    source_creation::{SourceRequest, add_source_to_subject},
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    knowledge_graph::subject::SubjectId,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

pub fn source_routes() -> Router<ApplicationState> {
    Router::new()
        .route(
            "/subjects/{subject_id}/sources",
            get(show_sources).post(add_source),
        )
        .route(
            "/subjects/{subject_id}/sources/{source_id}",
            delete(remove_source),
        )
}

async fn show_sources(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<Json<Vec<Source>>> {
    let user_id = authenticated_user.user_id;
    let sources = find_sources_of_subject(&state.database, user_id, subject_id).await?;
    Ok(Json(sources))
}

async fn add_source(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
    Json(request): Json<SourceRequest>,
) -> ApplicationResult<StatusCode> {
    add_source_to_subject(&state, authenticated_user.user_id, subject_id, request).await?;
    Ok(StatusCode::CREATED)
}

async fn remove_source(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path((subject_id, source_id)): Path<(SubjectId, SourceId)>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    unlink_source_from_subject(&state.database, user_id, subject_id, source_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
