use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get},
};
use schemars::JsonSchema;
use serde::Deserialize;
use url::Url;

use super::{
    source::{
        NewSource, Source, SourceId, SourceOrigin, find_or_insert_source, find_sources_of_subject,
        link_source_to_subject, unlink_source_from_subject,
    },
    webpage::read_webpage,
};
use crate::{
    accounts::{authenticated_user::AuthenticatedUser, user::UserId},
    knowledge_graph::subject::{SubjectId, find_subject_by_id},
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SourceRequest {
    Webpage { url: String },
    Text { title: String, content: String },
}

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

pub async fn add_source_to_subject(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
    request: SourceRequest,
) -> ApplicationResult<SourceId> {
    find_subject_by_id(&state.database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let source = match request {
        SourceRequest::Webpage { url } => {
            let url = Url::parse(url.trim())
                .map_err(|_| ApplicationError::InvalidInput("Enter a complete web address"))?;
            read_webpage(url).await?
        }
        SourceRequest::Text { title, content } => create_text_source(&title, &content)?,
    };
    let source_id = find_or_insert_source(&state.database, user_id, &source).await?;
    let mut database = state.database.acquire().await?;
    link_source_to_subject(&mut database, user_id, subject_id, source_id).await?;
    Ok(source_id)
}

fn create_text_source(title: &str, content: &str) -> ApplicationResult<NewSource> {
    let (title, content) = (title.trim(), content.trim());
    if title.is_empty() || content.is_empty() {
        return Err(ApplicationError::InvalidInput(
            "Enter a title and some text",
        ));
    }
    Ok(NewSource {
        title: title.to_owned(),
        origin: SourceOrigin::Text,
        content: content.to_owned(),
    })
}
