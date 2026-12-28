use axum::{
    Extension, Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post, put},
};
use axum_extra::extract::{CookieJar, cookie::Cookie};
use serde::{Deserialize, Serialize};

use super::{
    appearance::{Appearance, save_appearance},
    authenticated_user::{AuthenticatedUser, SESSION_COOKIE_NAME},
    cloud_settings::{CloudSettings, save_cloud_settings},
    content_access::{OpenedContent, open_content},
    credentials::{Credentials, CredentialsRequest},
    language::{Language, save_language},
    log_in::find_verified_user,
    password::hash_password,
    registration::{RegistrationPolicy, find_registration_policy},
    session::{SessionToken, create_session, delete_session},
    session_cookie::create_session_cookie,
    user::{PasswordOrigin, User, UserInsertion, find_user_by_id, insert_user},
};
use crate::{
    privacy::recovery_code::RecoveryCode,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

pub fn account_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/registration", get(show_registration))
        .route("/account", get(show_account).post(register))
        .route("/account/language", put(choose_language))
        .route("/account/appearance", put(choose_appearance))
        .route("/account/cloud-settings", put(choose_cloud_settings))
        .route("/session", post(log_in).delete(log_out))
}

#[derive(Serialize)]
struct RegistrationStatus {
    policy: RegistrationPolicy,
}

#[derive(Serialize)]
pub struct LoggedInUser {
    #[serde(flatten)]
    user: User,
    new_recovery_code: Option<RecoveryCode>,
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

async fn choose_appearance(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(appearance): Json<Appearance>,
) -> ApplicationResult<StatusCode> {
    save_appearance(&state.database, authenticated_user.user_id, appearance).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn choose_cloud_settings(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(settings): Json<CloudSettings>,
) -> ApplicationResult<StatusCode> {
    save_cloud_settings(&state.database, authenticated_user.user_id, settings).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn register(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
    Json(request): Json<CredentialsRequest>,
) -> ApplicationResult<(StatusCode, CookieJar, Json<LoggedInUser>)> {
    if find_registration_policy(&state.database).await? == RegistrationPolicy::Closed {
        return Err(ApplicationError::RegistrationClosed);
    }
    let Credentials { email, password } = Credentials::try_from(request)?;
    let password_hash = hash_password(password.clone()).await?;
    match insert_user(
        &state.database,
        &email,
        &password_hash,
        PasswordOrigin::ChosenByUser,
    )
    .await?
    {
        UserInsertion::Inserted(user) => {
            let opened_content = open_content(&state.database, user.id, password).await?;
            let (cookies, user) = start_session(&state, cookies, user, opened_content).await?;
            Ok((StatusCode::CREATED, cookies, user))
        }
        UserInsertion::EmailAlreadyRegistered => Err(ApplicationError::EmailAlreadyRegistered),
    }
}

async fn log_in(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
    Json(request): Json<CredentialsRequest>,
) -> ApplicationResult<(CookieJar, Json<LoggedInUser>)> {
    let credentials = Credentials::try_from(request)?;
    let password = credentials.password.clone();
    let user = find_verified_user(&state.database, credentials).await?;
    let opened_content = open_content(&state.database, user.id, password).await?;
    start_session(&state, cookies, user, opened_content).await
}

async fn log_out(
    State(state): State<ApplicationState>,
    authenticated_user: Option<Extension<AuthenticatedUser>>,
    cookies: CookieJar,
) -> ApplicationResult<(StatusCode, CookieJar)> {
    if let Some(Extension(AuthenticatedUser { user_id })) = authenticated_user {
        state.unlocked_content.forget(user_id);
    }
    if let Some(cookie) = cookies.get(SESSION_COOKIE_NAME) {
        let token = SessionToken::from_cookie_value(cookie.value());
        delete_session(&state.database, &token).await?;
    }
    let expired_cookie = Cookie::build(SESSION_COOKIE_NAME).path("/");
    Ok((StatusCode::NO_CONTENT, cookies.remove(expired_cookie)))
}

pub async fn start_session(
    state: &ApplicationState,
    cookies: CookieJar,
    user: User,
    opened_content: OpenedContent,
) -> ApplicationResult<(CookieJar, Json<LoggedInUser>)> {
    let token = create_session(&state.database, &opened_content.key).await?;
    let security = state.configuration.session_cookie_security;
    let cookie = create_session_cookie(SESSION_COOKIE_NAME, &token, security);
    let logged_in_user = LoggedInUser {
        user,
        new_recovery_code: opened_content.new_recovery_code,
    };
    Ok((cookies.add(cookie), Json(logged_in_user)))
}
