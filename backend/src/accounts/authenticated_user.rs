use axum::{
    extract::{FromRequestParts, Request, State},
    http::request::Parts,
    middleware::Next,
    response::Response,
};
use axum_extra::extract::CookieJar;

use super::{
    session::{SessionToken, find_content_key_by_session},
    user::UserId,
};
use crate::{
    privacy::content_key::ContentKey,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

pub const SESSION_COOKIE_NAME: &str = "session";

#[derive(Clone, Copy)]
pub struct AuthenticatedUser {
    pub user_id: UserId,
}

impl<RouterState: Sync> FromRequestParts<RouterState> for AuthenticatedUser {
    type Rejection = ApplicationError;

    async fn from_request_parts(
        parts: &mut Parts,
        _: &RouterState,
    ) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get()
            .copied()
            .ok_or(ApplicationError::NotLoggedIn)
    }
}

pub async fn open_session(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
    mut request: Request,
    next: Next,
) -> ApplicationResult<Response> {
    let Some(cookie) = cookies.get(SESSION_COOKIE_NAME) else {
        return Ok(next.run(request).await);
    };
    let token = SessionToken::from_cookie_value(cookie.value());
    let Some(key) = find_content_key_by_session(&state.database, &token).await? else {
        return Ok(next.run(request).await);
    };
    request
        .extensions_mut()
        .insert(AuthenticatedUser { user_id: key.owner });
    request.extensions_mut().insert(key.clone());
    Ok(run_unlocked(&state, key, next.run(request)).await)
}

pub async fn run_unlocked<Work: Future>(
    state: &ApplicationState,
    key: ContentKey,
    work: Work,
) -> Work::Output {
    state.unlocked_content.remember(key.clone());
    key.while_unlocked(work).await
}
