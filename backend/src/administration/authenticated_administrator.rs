use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::extract::CookieJar;

use super::{administrator::Administrator, administrator_session::find_administrator_by_session};
use crate::{
    accounts::session::SessionToken,
    server::{application_error::ApplicationError, application_state::ApplicationState},
};

pub const ADMINISTRATOR_COOKIE_NAME: &str = "administrator_session";

pub struct AuthenticatedAdministrator(pub Administrator);

impl FromRequestParts<ApplicationState> for AuthenticatedAdministrator {
    type Rejection = ApplicationError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &ApplicationState,
    ) -> Result<Self, Self::Rejection> {
        let cookies = CookieJar::from_headers(&parts.headers);
        let session_cookie = cookies
            .get(ADMINISTRATOR_COOKIE_NAME)
            .ok_or(ApplicationError::NotLoggedIn)?;
        let token = SessionToken::from_cookie_value(session_cookie.value());
        find_administrator_by_session(&state.database, &token)
            .await?
            .map(Self)
            .ok_or(ApplicationError::NotLoggedIn)
    }
}
