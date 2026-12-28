use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
};
use serde::Deserialize;

use super::{
    card_grouping::group_cards,
    practice_card::{
        PracticeCard, PracticeCardId, Recall, delete_card, find_card_level, find_cards,
        update_card_level,
    },
    practice_choice::{PracticeChoice, find_practice_choice, save_practice_choice},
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
struct ReviewRequest {
    recall: Recall,
}

pub fn practice_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/practice-cards", get(show_cards))
        .route("/practice-cards/{card_id}", delete(remove_card))
        .route("/practice-cards/{card_id}/reviews", post(review_card))
        .route(
            "/subjects/{subject_id}/practice-choice",
            get(show_choice).put(change_choice),
        )
        .route(
            "/subjects/{subject_id}/practice-card-groups",
            post(make_groups),
        )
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

async fn show_choice(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<Json<PracticeChoice>> {
    let user_id = authenticated_user.user_id;
    let choice = find_practice_choice(&state.database, user_id, subject_id).await?;
    Ok(Json(choice))
}

async fn change_choice(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
    Json(choice): Json<PracticeChoice>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    save_practice_choice(&state.database, user_id, subject_id, &choice).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn make_groups(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    find_subject_by_id(&state.database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    group_cards(&state, user_id, subject_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
