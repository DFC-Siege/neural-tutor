use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post, put},
};
use axum_extra::extract::{CookieJar, cookie::Cookie};
use serde::{Deserialize, Serialize};

use super::{
    authenticated_user::{AuthenticatedUser, SESSION_COOKIE_NAME},
    credentials::{Credentials, CredentialsRequest},
    language::{Language, save_language},
    log_in::require_correct_password,
    password::hash_password,
    registration::{RegistrationPolicy, find_registration_policy},
    session::{SessionToken, create_session, delete_session},
    session_cookie::create_session_cookie,
    user::{User, UserInsertion, find_user_by_id, find_user_with_password_by_email, insert_user},
};
use crate::server::{
    application_error::{ApplicationError, ApplicationResult},
    application_state::ApplicationState,
};

pub fn account_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/registration", get(show_registration))
        .route("/account", get(show_account).post(register))
        .route("/account/language", put(choose_language))
        .route("/session", post(log_in).delete(log_out))
}

#[derive(Serialize)]
struct RegistrationStatus {
    policy: RegistrationPolicy,
}

#[derive(Deserialize)]
struct LanguageChoice {
    language: Option<Language>,
}

async fn show_registration(
    State(state): State<ApplicationState>,
) -> ApplicationResult<Json<RegistrationStatus>> {
    let policy = find_registration_policy(&state.database).await?;
    Ok(Json(RegistrationStatus { policy }))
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

async fn choose_language(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(choice): Json<LanguageChoice>,
) -> ApplicationResult<StatusCode> {
    save_language(&state.database, authenticated_user.user_id, choice.language).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn register(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
    Json(request): Json<CredentialsRequest>,
) -> ApplicationResult<(StatusCode, CookieJar, Json<User>)> {
    if find_registration_policy(&state.database).await? == RegistrationPolicy::Closed {
        return Err(ApplicationError::RegistrationClosed);
    }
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
    let (user, password_hash) =
        find_user_with_password_by_email(&state.database, &credentials.email)
            .await?
            .map(|found| (found.user, found.password_hash))
            .unzip();
    require_correct_password(credentials.password, password_hash).await?;
    let user = user.ok_or(ApplicationError::IncorrectCredentials)?;
    let cookies = start_session(&state, cookies, &user).await?;
    Ok((cookies, Json(user)))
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
    let security = state.configuration.session_cookie_security;
    Ok(cookies.add(create_session_cookie(SESSION_COOKIE_NAME, &token, security)))
}
