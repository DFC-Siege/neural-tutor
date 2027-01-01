use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post, put},
};

use super::{
    correction::{
        LessonCorrection, UndoOutcome, find_corrections, mark_correction_seen, undo_correction,
    },
    lesson_check::check_requested_lesson,
    review_outcome::ReviewOutcome,
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    learning::inquiry::InquiryId,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

pub fn lesson_review_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/lesson-reviews/{inquiry_id}", post(check))
        .route("/lesson-corrections", get(show_corrections))
        .route("/lesson-corrections/{inquiry_id}", delete(undo))
        .route("/lesson-corrections/{inquiry_id}/seen", put(mark_seen))
}

async fn check(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(inquiry_id): Path<InquiryId>,
) -> ApplicationResult<Json<ReviewOutcome>> {
    let outcome = check_requested_lesson(&state, authenticated_user.user_id, inquiry_id).await?;
    Ok(Json(outcome))
}

async fn show_corrections(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<Vec<LessonCorrection>>> {
    let corrections = find_corrections(&state.database, authenticated_user.user_id).await?;
    Ok(Json(corrections))
}

async fn mark_seen(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(inquiry_id): Path<InquiryId>,
) -> ApplicationResult<StatusCode> {
    mark_correction_seen(&state.database, authenticated_user.user_id, inquiry_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn undo(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(inquiry_id): Path<InquiryId>,
) -> ApplicationResult<StatusCode> {
    match undo_correction(&state.database, authenticated_user.user_id, inquiry_id).await? {
        UndoOutcome::Undone => Ok(StatusCode::NO_CONTENT),
        UndoOutcome::NotFound => Err(ApplicationError::NotFound),
    }
}
