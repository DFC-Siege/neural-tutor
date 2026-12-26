use axum_extra::extract::cookie::{Cookie, SameSite};

use super::session::{SESSION_DURATION, SessionToken};
use crate::server::configuration::SessionCookieSecurity;

pub fn create_session_cookie(
    name: &'static str,
    token: &SessionToken,
    security: SessionCookieSecurity,
) -> Cookie<'static> {
    Cookie::build((name, token.as_str().to_owned()))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Strict)
        .secure(security == SessionCookieSecurity::HttpsOnly)
        .max_age(SESSION_DURATION)
        .build()
}
