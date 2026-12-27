use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get},
};
use serde::{Deserialize, Serialize};

use super::{
    AccessToken, AccessTokenId, AccessTokenSummary, create_access_token, delete_access_token,
    find_access_tokens,
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    privacy::content_key::ContentKey,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Deserialize)]
struct AccessTokenRequest {
    name: String,
}

#[derive(Serialize)]
struct CreatedAccessToken {
    token: AccessToken,
}

pub fn access_token_routes() -> Router<ApplicationState> {
    Router::new()
        .route(
            "/access-tokens",
            get(show_access_tokens).post(add_access_token),
        )
        .route("/access-tokens/{token_id}", delete(remove_access_token))
}

async fn show_access_tokens(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<Vec<AccessTokenSummary>>> {
    let tokens = find_access_tokens(&state.database, authenticated_user.user_id).await?;
    Ok(Json(tokens))
}

async fn add_access_token(
    State(state): State<ApplicationState>,
    Extension(key): Extension<ContentKey>,
    Json(request): Json<AccessTokenRequest>,
) -> ApplicationResult<(StatusCode, Json<CreatedAccessToken>)> {
    let name = request.name.trim();
    if name.is_empty() {
        return Err(ApplicationError::InvalidInput("Give the token a name"));
    }
    let token = create_access_token(&state.database, &key, name).await?;
    Ok((StatusCode::CREATED, Json(CreatedAccessToken { token })))
}

async fn remove_access_token(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(token_id): Path<AccessTokenId>,
) -> ApplicationResult<StatusCode> {
    delete_access_token(&state.database, authenticated_user.user_id, token_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
