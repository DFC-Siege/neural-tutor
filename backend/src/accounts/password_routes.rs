use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{post, put},
};
use axum_extra::extract::CookieJar;
use serde::{Deserialize, Serialize};

use super::{
    authenticated_user::AuthenticatedUser,
    content_access::{
        OpenedContent, mark_recovery_code_saved, open_content, recover_content,
        renew_recovery_code, replace_password,
    },
    credentials::{Credentials, CredentialsRequest, EmailAddress, Password},
    fresh_start::{choose_first_password, start_without_content},
    log_in::{find_verified_user, require_password_of_user},
    routes::{LoggedInUser, start_session},
    user::{User, find_user_with_password_by_email},
};
use crate::{
    privacy::recovery_code::RecoveryCode,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Deserialize)]
struct RecoveryRequest {
    email: String,
    recovery_code: String,
    new_password: String,
}

#[derive(Deserialize)]
struct NewPasswordRequest {
    #[serde(flatten)]
    credentials: CredentialsRequest,
    new_password: String,
}

#[derive(Deserialize)]
struct PasswordChange {
    password: String,
    new_password: String,
}

#[derive(Deserialize)]
struct PasswordConfirmation {
    password: String,
}

#[derive(Serialize)]
struct RenewedCode {
    recovery_code: RecoveryCode,
}

pub fn password_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/account/recovery", post(recover_account))
        .route("/account/fresh-start", post(start_fresh))
        .route("/account/first-password", post(replace_temporary_password))
        .route("/account/password", put(change_password))
        .route("/account/recovery-code", post(create_recovery_code))
        .route("/account/recovery-code/saved", put(confirm_recovery_code))
}

async fn recover_account(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
    Json(request): Json<RecoveryRequest>,
) -> ApplicationResult<(CookieJar, Json<LoggedInUser>)> {
    let email = EmailAddress::parse(&request.email)?;
    let new_password = Password::parse(request.new_password)?;
    let code = RecoveryCode::parse(&request.recovery_code)
        .ok_or(ApplicationError::IncorrectRecoveryCode)?;
    let user = find_user_with_password_by_email(&state.database, &email)
        .await?
        .ok_or(ApplicationError::IncorrectRecoveryCode)?
        .user;
    let key = recover_content(&state.database, user.id, &code, new_password).await?;
    let opened_content = OpenedContent {
        key,
        new_recovery_code: None,
    };
    start_session(&state, cookies, user, opened_content).await
}

async fn start_fresh(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
    Json(request): Json<NewPasswordRequest>,
) -> ApplicationResult<(CookieJar, Json<LoggedInUser>)> {
    let (user, new_password) = verify_replacement(&state, request).await?;
    let opened_content = start_without_content(&state.database, user.id, new_password).await?;
    start_session(&state, cookies, user, opened_content).await
}

async fn replace_temporary_password(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
    Json(request): Json<NewPasswordRequest>,
) -> ApplicationResult<(CookieJar, Json<LoggedInUser>)> {
    let (user, new_password) = verify_replacement(&state, request).await?;
    let opened_content = choose_first_password(&state.database, user.id, new_password).await?;
    start_session(&state, cookies, user, opened_content).await
}

async fn verify_replacement(
    state: &ApplicationState,
    request: NewPasswordRequest,
) -> ApplicationResult<(User, Password)> {
    let credentials = Credentials::try_from(request.credentials)?;
    let new_password = Password::parse(request.new_password)?;
    if credentials.password == new_password {
        return Err(ApplicationError::InvalidInput(
            "Choose a different password than the current one",
        ));
    }
    let user = find_verified_user(&state.database, credentials).await?;
    Ok((user, new_password))
}

async fn change_password(
    State(state): State<ApplicationState>,
    cookies: CookieJar,
    authenticated_user: AuthenticatedUser,
    Json(change): Json<PasswordChange>,
) -> ApplicationResult<(CookieJar, Json<LoggedInUser>)> {
    let user_id = authenticated_user.user_id;
    let new_password = Password::parse(change.new_password)?;
    let password = Password::parse(change.password)?;
    let user = require_password_of_user(&state.database, user_id, password.clone()).await?;
    let opened_content = open_content(&state.database, user_id, password).await?;
    replace_password(&state.database, opened_content.key.clone(), new_password).await?;
    start_session(&state, cookies, user, opened_content).await
}

async fn create_recovery_code(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(confirmation): Json<PasswordConfirmation>,
) -> ApplicationResult<Json<RenewedCode>> {
    let user_id = authenticated_user.user_id;
    let password = Password::parse(confirmation.password)?;
    require_password_of_user(&state.database, user_id, password.clone()).await?;
    let opened_content = open_content(&state.database, user_id, password).await?;
    let recovery_code = renew_recovery_code(&state.database, &opened_content.key).await?;
    Ok(Json(RenewedCode { recovery_code }))
}

async fn confirm_recovery_code(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<StatusCode> {
    mark_recovery_code_saved(&state.database, authenticated_user.user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
