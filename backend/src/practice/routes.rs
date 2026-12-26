use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
};
use serde::Deserialize;

use super::practice_card::{
    PracticeCard, PracticeCardId, Recall, delete_card, find_card_level, find_cards,
    update_card_level,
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

pub fn practice_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/practice-cards", get(show_cards))
        .route("/practice-cards/{card_id}", delete(remove_card))
        .route("/practice-cards/{card_id}/reviews", post(review_card))
}

async fn show_cards(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<Vec<PracticeCard>>> {
    let cards = find_cards(&state.database, authenticated_user.user_id).await?;
    Ok(Json(cards))
}

async fn review_card(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(card_id): Path<PracticeCardId>,
    Json(request): Json<ReviewRequest>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    let level = find_card_level(&state.database, user_id, card_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let level = match request.recall {
        Recall::Remembered => level.raised(),
        Recall::Forgotten => level.lowered(),
    };
    update_card_level(&state.database, user_id, card_id, level).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_card(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(card_id): Path<PracticeCardId>,
) -> ApplicationResult<StatusCode> {
    delete_card(&state.database, authenticated_user.user_id, card_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
