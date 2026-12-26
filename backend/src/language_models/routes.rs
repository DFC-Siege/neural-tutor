use axum::{Json, Router, extract::State, http::StatusCode, routing::get};

use super::{
    connection::{
        LanguageModelConnectionSummary, find_language_model_connection,
        save_language_model_connection,
    },
    connection_request::LanguageModelConnectionRequest,
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

pub fn language_model_routes() -> Router<ApplicationState> {
    Router::new().route(
        "/language-model-connection",
        get(show_language_model_connection).put(replace_language_model_connection),
    )
}

async fn show_language_model_connection(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<Option<LanguageModelConnectionSummary>>> {
    let connection = find_language_model_connection(
        &state.database,
        &state.configuration.encryption_key,
        authenticated_user.user_id,
    )
    .await?;
    Ok(Json(connection.map(LanguageModelConnectionSummary::from)))
}

async fn replace_language_model_connection(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(request): Json<LanguageModelConnectionRequest>,
) -> ApplicationResult<StatusCode> {
    let previous_connection = find_language_model_connection(
        &state.database,
        &state.configuration.encryption_key,
        authenticated_user.user_id,
    )
    .await?;
    let connection = request.apply_to(previous_connection)?;
    save_language_model_connection(
        &state.database,
        &state.configuration.encryption_key,
        authenticated_user.user_id,
        &connection,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
