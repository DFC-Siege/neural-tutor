use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::extract::CookieJar;

use super::{
    session::{SessionToken, find_user_id_by_session},
    user::UserId,
};
use crate::server::{application_error::ApplicationError, application_state::ApplicationState};

pub const SESSION_COOKIE_NAME: &str = "session";

pub struct AuthenticatedUser {
    pub user_id: UserId,
}

impl FromRequestParts<ApplicationState> for AuthenticatedUser {
    type Rejection = ApplicationError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &ApplicationState,
    ) -> Result<Self, Self::Rejection> {
        let cookies = CookieJar::from_headers(&parts.headers);
        let session_cookie = cookies
            .get(SESSION_COOKIE_NAME)
            .ok_or(ApplicationError::NotLoggedIn)?;
        let token = SessionToken::from_cookie_value(session_cookie.value());
        let user_id = find_user_id_by_session(&state.database, &token)
            .await?
            .ok_or(ApplicationError::NotLoggedIn)?;
        Ok(Self { user_id })
    }
}
