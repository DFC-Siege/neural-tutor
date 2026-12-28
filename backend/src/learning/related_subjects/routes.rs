use axum::{
    Json, Router,
    extract::{Path, State},
    routing::post,
};

use serde::Serialize;

use super::{
    subject_suggestion::{SubjectSuggestionId, accept_suggestion},
    suggestion_matching::match_suggestions,
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    learning::routes::SubjectReference,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

#[derive(Serialize)]
struct FoundMatches {
    matched_count: usize,
}

pub fn related_subject_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/subject-suggestions/matches", post(find_matches))
        .route(
            "/subject-suggestions/{suggestion_id}/subject",
            post(open_suggestion),
        )
}

async fn find_matches(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<FoundMatches>> {
    let matched_count = match_suggestions(&state, authenticated_user.user_id).await?;
    Ok(Json(FoundMatches { matched_count }))
}

async fn open_suggestion(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(suggestion_id): Path<SubjectSuggestionId>,
) -> ApplicationResult<Json<SubjectReference>> {
    let user_id = authenticated_user.user_id;
    let subject_id = accept_suggestion(&state.database, user_id, suggestion_id).await?;
    Ok(Json(SubjectReference { subject_id }))
}
