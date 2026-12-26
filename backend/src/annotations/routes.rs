use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, put},
};
use serde::Deserialize;

use super::{
    bookmark::{Bookmark, delete_bookmark, find_bookmarks, insert_bookmark},
    note::{
        Note, NoteChange, NoteContent, NoteId, delete_note, find_notes, insert_note, update_note,
    },
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    knowledge_graph::subject::SubjectId,
    learning::inquiry::InquiryId,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Deserialize)]
struct NoteRequest {
    content: String,
}

impl NoteRequest {
    fn parse_content(&self) -> ApplicationResult<NoteContent> {
        NoteContent::parse(&self.content).ok_or(ApplicationError::InvalidInput(
            "Write a note of 1 to 20000 characters",
        ))
    }
}

pub fn annotation_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/bookmarks", get(show_bookmarks))
        .route(
            "/inquiries/{inquiry_id}/bookmark",
            put(add_bookmark).delete(remove_bookmark),
        )
        .route(
            "/subjects/{subject_id}/notes",
            get(show_notes).post(add_note),
        )
        .route("/notes/{note_id}", put(change_note).delete(remove_note))
}

async fn show_bookmarks(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<Vec<Bookmark>>> {
    let bookmarks = find_bookmarks(&state.database, authenticated_user.user_id).await?;
    Ok(Json(bookmarks))
}

async fn add_bookmark(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(inquiry_id): Path<InquiryId>,
) -> ApplicationResult<StatusCode> {
    insert_bookmark(&state.database, authenticated_user.user_id, inquiry_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_bookmark(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(inquiry_id): Path<InquiryId>,
) -> ApplicationResult<StatusCode> {
    delete_bookmark(&state.database, authenticated_user.user_id, inquiry_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn show_notes(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<Json<Vec<Note>>> {
    let notes = find_notes(&state.database, authenticated_user.user_id, subject_id).await?;
    Ok(Json(notes))
}

async fn add_note(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
    Json(request): Json<NoteRequest>,
) -> ApplicationResult<StatusCode> {
    let content = request.parse_content()?;
    let user_id = authenticated_user.user_id;
    match insert_note(&state.database, user_id, subject_id, &content).await? {
        NoteChange::Saved => Ok(StatusCode::CREATED),
        NoteChange::NotFound => Err(ApplicationError::NotFound),
    }
}

async fn change_note(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(note_id): Path<NoteId>,
    Json(request): Json<NoteRequest>,
) -> ApplicationResult<StatusCode> {
    let content = request.parse_content()?;
    match update_note(
        &state.database,
        authenticated_user.user_id,
        note_id,
        &content,
    )
    .await?
    {
        NoteChange::Saved => Ok(StatusCode::NO_CONTENT),
        NoteChange::NotFound => Err(ApplicationError::NotFound),
    }
}

async fn remove_note(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(note_id): Path<NoteId>,
) -> ApplicationResult<StatusCode> {
    delete_note(&state.database, authenticated_user.user_id, note_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
