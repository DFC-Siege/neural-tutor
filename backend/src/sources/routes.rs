use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
};

use serde::{Deserialize, Serialize};

use super::{
    source::{Source, SourceId, find_sources_of_subject, unlink_source_from_subject},
    source_creation::{SourceRequest, add_source_to_subject, find_sources_on_the_web},
    source_purpose::SourcePurpose,
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    knowledge_graph::subject::{SubjectId, find_subject_by_id},
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Deserialize)]
struct WebSearchRequest {
    purpose: SourcePurpose,
}

#[derive(Serialize)]
struct WebSearchResult {
    found_count: usize,
}

pub fn source_routes() -> Router<ApplicationState> {
    Router::new()
        .route(
            "/subjects/{subject_id}/sources",
            get(show_sources).post(add_source),
        )
        .route(
            "/subjects/{subject_id}/source-searches",
            post(search_the_web),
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

async fn search_the_web(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
    Json(request): Json<WebSearchRequest>,
) -> ApplicationResult<Json<WebSearchResult>> {
    let user_id = authenticated_user.user_id;
    let subject = find_subject_by_id(&state.database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let source_ids = find_sources_on_the_web(&state, user_id, &subject, request.purpose).await?;
    Ok(Json(WebSearchResult {
        found_count: source_ids.len(),
    }))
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
