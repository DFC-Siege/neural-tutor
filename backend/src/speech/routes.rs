use axum::{
    Json, Router,
    extract::{Query, State},
    http::header,
    response::IntoResponse,
    routing::get,
};
use serde::Deserialize;

use super::{
    speech_engine::read_aloud,
    voice::{SpokenLanguages, find_spoken_languages},
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

#[derive(Deserialize)]
struct SpeechRequest {
    text: String,
    language_code: String,
}

pub fn speech_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/speech", get(speak))
        .route("/spoken-languages", get(show_spoken_languages))
}

async fn show_spoken_languages(
    State(state): State<ApplicationState>,
    _: AuthenticatedUser,
) -> Json<SpokenLanguages> {
    Json(find_spoken_languages(&state.configuration))
}

async fn speak(
    State(state): State<ApplicationState>,
    _: AuthenticatedUser,
    Query(request): Query<SpeechRequest>,
) -> ApplicationResult<impl IntoResponse> {
    let SpeechRequest {
        text,
        language_code,
    } = request;
    let audio = read_aloud(&state.configuration, &text, &language_code).await?;
    let headers = [
        (header::CONTENT_TYPE, "audio/mpeg"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::CACHE_CONTROL, "private, max-age=2592000"),
    ];
    Ok((headers, audio))
}
