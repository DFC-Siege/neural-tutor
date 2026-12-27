use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, put},
};
use serde::{Deserialize, Serialize};

use super::{
    administrator::{
        Administrator, AdministratorId, AdministratorInsertion, delete_administrator,
        find_administrators, insert_administrator,
    },
    authenticated_administrator::AuthenticatedAdministrator,
    user_management::{ManagedUser, UserChange, delete_user, find_managed_users, replace_password},
};
use crate::{
    accounts::{
        credentials::{Credentials, CredentialsRequest, Password},
        password::hash_password,
        registration::{RegistrationPolicy, change_registration_policy, find_registration_policy},
        user::{PasswordOrigin, UserId, UserInsertion, insert_user},
    },
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Serialize, Deserialize)]
struct RegistrationSettings {
    policy: RegistrationPolicy,
}

#[derive(Deserialize)]
struct PasswordRequest {
    password: String,
}

pub fn administration_routes() -> Router<ApplicationState> {
    Router::new()
        .route(
            "/registration",
            get(show_registration).put(change_registration),
        )
        .route("/users", get(show_users).post(add_user))
        .route("/users/{user_id}", delete(remove_user))
        .route("/users/{user_id}/password", put(change_password))
        .route(
            "/administrators",
            get(show_administrators).post(add_administrator),
        )
        .route(
            "/administrators/{administrator_id}",
            delete(remove_administrator),
        )
}

async fn show_registration(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
) -> ApplicationResult<Json<RegistrationSettings>> {
    let policy = find_registration_policy(&state.database).await?;
    Ok(Json(RegistrationSettings { policy }))
}

async fn change_registration(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Json(settings): Json<RegistrationSettings>,
) -> ApplicationResult<StatusCode> {
    change_registration_policy(&state.database, settings.policy).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn show_users(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
) -> ApplicationResult<Json<Vec<ManagedUser>>> {
    Ok(Json(find_managed_users(&state.database).await?))
}

async fn add_user(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Json(request): Json<CredentialsRequest>,
) -> ApplicationResult<StatusCode> {
    let Credentials { email, password } = request.try_into()?;
    let password_hash = hash_password(password).await?;
    match insert_user(
        &state.database,
        &email,
        &password_hash,
        PasswordOrigin::GivenByAdministrator,
    )
    .await?
    {
        UserInsertion::Inserted(_) => Ok(StatusCode::CREATED),
        UserInsertion::EmailAlreadyRegistered => Err(ApplicationError::EmailAlreadyRegistered),
    }
}

async fn change_password(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path(user_id): Path<UserId>,
    Json(request): Json<PasswordRequest>,
) -> ApplicationResult<StatusCode> {
    let password_hash = hash_password(Password::parse(request.password)?).await?;
    state.unlocked_content.forget(user_id);
    respond_to_change(replace_password(&state.database, user_id, &password_hash).await?)
}

async fn remove_user(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path(user_id): Path<UserId>,
) -> ApplicationResult<StatusCode> {
    state.unlocked_content.forget(user_id);
    respond_to_change(delete_user(&state.database, user_id).await?)
}

fn respond_to_change(change: UserChange) -> ApplicationResult<StatusCode> {
    match change {
        UserChange::Changed => Ok(StatusCode::NO_CONTENT),
        UserChange::NotFound => Err(ApplicationError::NotFound),
    }
}

async fn show_administrators(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
) -> ApplicationResult<Json<Vec<Administrator>>> {
    Ok(Json(find_administrators(&state.database).await?))
}

async fn add_administrator(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Json(request): Json<CredentialsRequest>,
) -> ApplicationResult<StatusCode> {
    let Credentials { email, password } = request.try_into()?;
    let password_hash = hash_password(password).await?;
    match insert_administrator(&state.database, &email, &password_hash).await? {
        AdministratorInsertion::Inserted => Ok(StatusCode::CREATED),
        AdministratorInsertion::EmailAlreadyRegistered => {
            Err(ApplicationError::EmailAlreadyRegistered)
        }
    }
}

async fn remove_administrator(
    State(state): State<ApplicationState>,
    AuthenticatedAdministrator(current_administrator): AuthenticatedAdministrator,
    Path(administrator_id): Path<AdministratorId>,
) -> ApplicationResult<StatusCode> {
    if administrator_id == current_administrator.id {
        return Err(ApplicationError::InvalidInput(
            "Ask another administrator to remove you",
        ));
    }
    delete_administrator(&state.database, administrator_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
