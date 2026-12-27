use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post, put},
};
use serde::Deserialize;

use super::{
    bookmark::{
        Bookmark, BookmarkId, BookmarkInsertion, delete_bookmark, find_bookmarks, replace_bookmarks,
    },
    favorite::{delete_favorite, find_favorites, insert_favorite},
    note::{
        Note, NoteChange, NoteContent, NoteId, delete_note, find_notes, insert_note,
        insert_passage_note, update_note,
    },
    passage::{PassageRequest, SelectedPassage},
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    knowledge_graph::subject::{SubjectId, find_subject_by_id},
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

#[derive(Deserialize)]
struct PassageNoteRequest {
    content: String,
    passage: PassageRequest,
}

#[derive(Deserialize)]
struct BookmarkRequest {
    passage: PassageRequest,
    replaced_bookmark_ids: Vec<BookmarkId>,
}

fn parse_note(content: &str) -> ApplicationResult<NoteContent> {
    NoteContent::parse(content).ok_or(ApplicationError::InvalidInput(
        "Write a note of 1 to 20000 characters",
    ))
}

pub fn annotation_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/favorites", get(show_favorites))
        .route(
            "/subjects/{subject_id}/favorite",
            put(add_favorite).delete(remove_favorite),
        )
        .route("/bookmarks", get(show_bookmarks))
        .route("/inquiries/{inquiry_id}/bookmarks", post(add_bookmark))
        .route("/bookmarks/{bookmark_id}", delete(remove_bookmark))
        .route(
            "/subjects/{subject_id}/notes",
            get(show_notes).post(add_note),
        )
        .route("/inquiries/{inquiry_id}/notes", post(add_passage_note))
        .route("/notes/{note_id}", put(change_note).delete(remove_note))
}

async fn show_favorites(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<Vec<SubjectId>>> {
    let favorites = find_favorites(&state.database, authenticated_user.user_id).await?;
    Ok(Json(favorites))
}

async fn add_favorite(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    find_subject_by_id(&state.database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    insert_favorite(&state.database, user_id, subject_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_favorite(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<StatusCode> {
    delete_favorite(&state.database, authenticated_user.user_id, subject_id).await?;
    Ok(StatusCode::NO_CONTENT)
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
    Json(request): Json<BookmarkRequest>,
) -> ApplicationResult<StatusCode> {
    let highlight = SelectedPassage::try_from(request.passage)?;
    let replaced_ids = &request.replaced_bookmark_ids;
    let user_id = authenticated_user.user_id;
    match replace_bookmarks(
        &state.database,
        user_id,
        inquiry_id,
        replaced_ids,
        &highlight,
    )
    .await?
    {
        BookmarkInsertion::Inserted => Ok(StatusCode::CREATED),
        BookmarkInsertion::InquiryNotFound => Err(ApplicationError::NotFound),
    }
}

async fn remove_bookmark(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(bookmark_id): Path<BookmarkId>,
) -> ApplicationResult<StatusCode> {
    delete_bookmark(&state.database, authenticated_user.user_id, bookmark_id).await?;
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
    let content = parse_note(&request.content)?;
    let user_id = authenticated_user.user_id;
    match insert_note(&state.database, user_id, subject_id, &content).await? {
        NoteChange::Saved => Ok(StatusCode::CREATED),
        NoteChange::NotFound => Err(ApplicationError::NotFound),
    }
}

async fn add_passage_note(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(inquiry_id): Path<InquiryId>,
    Json(request): Json<PassageNoteRequest>,
) -> ApplicationResult<StatusCode> {
    let content = parse_note(&request.content)?;
    let passage = SelectedPassage::try_from(request.passage)?;
    let user_id = authenticated_user.user_id;
    match insert_passage_note(&state.database, user_id, inquiry_id, &passage, &content).await? {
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
    let content = parse_note(&request.content)?;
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
