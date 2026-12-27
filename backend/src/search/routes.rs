use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};
use serde::{Deserialize, Serialize};

use super::{
    lesson_search::{FoundLesson, FoundSubject, search_lessons, search_subjects},
    text_matching::SearchWords,
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

const MAXIMUM_WORDS: usize = 12;

#[derive(Deserialize)]
struct SearchRequest {
    text: String,
}

#[derive(Default, Serialize)]
struct SearchResults {
    subjects: Vec<FoundSubject>,
    lessons: Vec<FoundLesson>,
}

pub fn search_routes() -> Router<ApplicationState> {
    Router::new().route("/search", get(search))
}

async fn search(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Query(request): Query<SearchRequest>,
) -> ApplicationResult<Json<SearchResults>> {
    let user_id = authenticated_user.user_id;
    let Some(words) = SearchWords::parse(&request.text, MAXIMUM_WORDS) else {
        return Ok(Json(SearchResults::default()));
    };
    Ok(Json(SearchResults {
        subjects: search_subjects(&state.database, user_id, &words).await?,
        lessons: search_lessons(&state.database, user_id, &words).await?,
    }))
}
