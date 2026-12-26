use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};

use super::{
    authenticated_user::{AuthenticatedUser, SESSION_COOKIE_NAME},
    credentials::{Credentials, CredentialsRequest},
    password::{
        PasswordVerification, hash_password, simulate_password_verification, verify_password,
    },
    session::{SESSION_DURATION, SessionToken, create_session, delete_session},
    user::{User, UserInsertion, find_user_by_id, find_user_with_password_by_email, insert_user},
};
use crate::server::{
    application_error::{ApplicationError, ApplicationResult},
    application_state::ApplicationState,
    configuration::SessionCookieSecurity,
};

pub fn account_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/account", get(show_account).post(register))
        .route("/session", post(log_in).delete(log_out))
}

async fn show_account(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<User>> {
    find_user_by_id(&state.database, authenticated_user.user_id)
        .await?
        .map(Json)
        .ok_or(ApplicationError::NotLoggedIn)
}

async fn register(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
    Json(request): Json<CredentialsRequest>,
) -> ApplicationResult<(StatusCode, CookieJar, Json<User>)> {
    let credentials = Credentials::try_from(request)?;
    let password_hash = hash_password(credentials.password).await?;
    match insert_user(&state.database, &credentials.email, &password_hash).await? {
        UserInsertion::Inserted(user) => {
            let cookies = start_session(&state, cookies, &user).await?;
            Ok((StatusCode::CREATED, cookies, Json(user)))
        }
        UserInsertion::EmailAlreadyRegistered => Err(ApplicationError::EmailAlreadyRegistered),
    }
}

async fn log_in(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
    Json(request): Json<CredentialsRequest>,
) -> ApplicationResult<(CookieJar, Json<User>)> {
    let credentials = Credentials::try_from(request)?;
    let Some(user_with_password) =
        find_user_with_password_by_email(&state.database, &credentials.email).await?
    else {
        simulate_password_verification(credentials.password).await?;
        return Err(ApplicationError::IncorrectCredentials);
    };
    match verify_password(credentials.password, user_with_password.password_hash).await? {
        PasswordVerification::Correct => {
            let cookies = start_session(&state, cookies, &user_with_password.user).await?;
            Ok((cookies, Json(user_with_password.user)))
        }
        PasswordVerification::Incorrect => Err(ApplicationError::IncorrectCredentials),
    }
}

async fn log_out(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
) -> ApplicationResult<(StatusCode, CookieJar)> {
    if let Some(cookie) = cookies.get(SESSION_COOKIE_NAME) {
        let token = SessionToken::from_cookie_value(cookie.value());
        delete_session(&state.database, &token).await?;
    }
    let expired_cookie = Cookie::build(SESSION_COOKIE_NAME).path("/");
    Ok((StatusCode::NO_CONTENT, cookies.remove(expired_cookie)))
}

async fn start_session(
    state: &ApplicationState,
    cookies: CookieJar,
    user: &User,
) -> ApplicationResult<CookieJar> {
    let token = create_session(&state.database, user.id).await?;
    let is_https_only =
        state.configuration.session_cookie_security == SessionCookieSecurity::HttpsOnly;
    let cookie = Cookie::build((SESSION_COOKIE_NAME, token.as_str().to_owned()))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Strict)
        .secure(is_https_only)
        .max_age(SESSION_DURATION);
    Ok(cookies.add(cookie))
}
