use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, put},
};
use serde::Serialize;

use super::{
    authenticated_administrator::AuthenticatedAdministrator,
    user_management::{SharedModelAccess, UserChange, change_shared_model_access},
};
use crate::{
    accounts::user::UserId,
    language_models::{
        connection::LanguageModelConnectionSummary,
        display_name::DisplayName,
        model_purpose::resume_paused_work,
        shared_model::{
            SharedModel, SharedModelRequest, connection_check::check_connection,
            delete_shared_model, find_shared_model, save_shared_model,
        },
    },
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Serialize)]
struct SharedModelSummary {
    name: Option<DisplayName>,
    connection: LanguageModelConnectionSummary,
    monthly_request_limit: i32,
}

impl From<SharedModel> for SharedModelSummary {
    fn from(model: SharedModel) -> Self {
        Self {
            name: model.name,
            connection: model.connection.into(),
            monthly_request_limit: model.monthly_request_limit,
        }
    }
}

pub fn shared_model_routes() -> Router<ApplicationState> {
    Router::new()
        .route(
            "/shared-language-model",
            get(show_model).put(change_model).delete(remove_model),
        )
        .route(
            "/users/{user_id}/shared-language-model",
            put(allow_user).delete(refuse_user),
        )
}

async fn show_model(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
) -> ApplicationResult<Json<Option<SharedModelSummary>>> {
    let model = find_shared_model(&state.database).await?;
    Ok(Json(model.map(SharedModelSummary::from)))
}

async fn change_model(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Json(request): Json<SharedModelRequest>,
) -> ApplicationResult<StatusCode> {
    let model = request.apply_to(find_shared_model(&state.database).await?)?;
    check_connection(&state, &model.connection).await?;
    save_shared_model(&state.database, &model).await?;
    resume_paused_work(&state.database).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_model(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
) -> ApplicationResult<StatusCode> {
    delete_shared_model(&state.database).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn allow_user(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path(user_id): Path<UserId>,
) -> ApplicationResult<StatusCode> {
    change_access(&state, user_id, SharedModelAccess::Allowed).await
}

async fn refuse_user(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path(user_id): Path<UserId>,
) -> ApplicationResult<StatusCode> {
    change_access(&state, user_id, SharedModelAccess::Refused).await
}

async fn change_access(
    state: &ApplicationState,
    user_id: UserId,
    access: SharedModelAccess,
) -> ApplicationResult<StatusCode> {
    resume_paused_work(&state.database).await?;
    match change_shared_model_access(&state.database, user_id, access).await? {
        UserChange::Changed => Ok(StatusCode::NO_CONTENT),
        UserChange::NotFound => Err(ApplicationError::NotFound),
    }
}
