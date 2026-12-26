use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use axum_extra::extract::{CookieJar, cookie::Cookie};

use super::{
    administrator::{Administrator, find_administrator_with_password},
    administrator_session::{create_administrator_session, delete_administrator_session},
    authenticated_administrator::{ADMINISTRATOR_COOKIE_NAME, AuthenticatedAdministrator},
};
use crate::{
    accounts::{
        credentials::{Credentials, CredentialsRequest},
        log_in::require_correct_password,
        session::SessionToken,
        session_cookie::create_session_cookie,
    },
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

pub fn administrator_session_routes() -> Router<ApplicationState> {
    Router::new().route(
        "/session",
        get(show_administrator).post(log_in).delete(log_out),
    )
}

async fn show_administrator(
    AuthenticatedAdministrator(administrator): AuthenticatedAdministrator,
) -> Json<Administrator> {
    Json(administrator)
}

async fn log_in(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
    Json(request): Json<CredentialsRequest>,
) -> ApplicationResult<(CookieJar, Json<Administrator>)> {
    let Credentials { email, password } = request.try_into()?;
    let (administrator, password_hash) = find_administrator_with_password(&state.database, &email)
        .await?
        .map(|found| (found.administrator, found.password_hash))
        .unzip();
    require_correct_password(password, password_hash).await?;
    let administrator = administrator.ok_or(ApplicationError::IncorrectCredentials)?;
    let token = create_administrator_session(&state.database, administrator.id).await?;
    let security = state.configuration.session_cookie_security;
    let cookie = create_session_cookie(ADMINISTRATOR_COOKIE_NAME, &token, security);
    Ok((cookies.add(cookie), Json(administrator)))
}

async fn log_out(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
) -> ApplicationResult<(StatusCode, CookieJar)> {
    if let Some(cookie) = cookies.get(ADMINISTRATOR_COOKIE_NAME) {
        let token = SessionToken::from_cookie_value(cookie.value());
        delete_administrator_session(&state.database, &token).await?;
    }
    let expired_cookie = Cookie::build(ADMINISTRATOR_COOKIE_NAME).path("/");
    Ok((StatusCode::NO_CONTENT, cookies.remove(expired_cookie)))
}
