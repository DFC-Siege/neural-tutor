use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
};
use serde::Deserialize;

use super::word::{
    Recall, Word, WordId, delete_word, find_word_level, find_words, update_word_level,
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Deserialize)]
struct ReviewRequest {
    recall: Recall,
}

pub fn vocabulary_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/vocabulary", get(show_words))
        .route("/vocabulary/{word_id}", delete(remove_word))
        .route("/vocabulary/{word_id}/reviews", post(review_word))
}

async fn show_words(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<Vec<Word>>> {
    let words = find_words(&state.database, authenticated_user.user_id).await?;
    Ok(Json(words))
}

async fn review_word(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(word_id): Path<WordId>,
    Json(request): Json<ReviewRequest>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    let level = find_word_level(&state.database, user_id, word_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let level = match request.recall {
        Recall::Remembered => level.raised(),
        Recall::Forgotten => level.lowered(),
    };
    update_word_level(&state.database, user_id, word_id, level).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_word(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(word_id): Path<WordId>,
) -> ApplicationResult<StatusCode> {
    delete_word(&state.database, authenticated_user.user_id, word_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
