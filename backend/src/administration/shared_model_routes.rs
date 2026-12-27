use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, put},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::authenticated_administrator::AuthenticatedAdministrator;
use crate::{
    accounts::user::UserId,
    language_models::{
        connection::LanguageModelConnectionSummary,
        display_name::DisplayName,
        model_purpose::resume_paused_work,
        shared_model::{
            SharedModel, SharedModelId, SharedModelUpdate,
            access::{AccessGrant, grant_access, withdraw_access},
            connection_check::check_connection,
            default_model::{
                DefaultChoice, choose_default_model, clear_default_model, find_default_model_id,
            },
            delete_shared_model, find_shared_models, insert_shared_model,
            request::{SharedModelRequest, require_limit},
            task::ModelTask,
            update_shared_model,
        },
    },
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Serialize)]
struct SharedModelSummary {
    id: SharedModelId,
    name: Option<DisplayName>,
    connection: LanguageModelConnectionSummary,
    tasks: Vec<ModelTask>,
    monthly_request_limit: i32,
    is_default: bool,
}

#[derive(Deserialize)]
struct AccessRequest {
    monthly_request_limit: Option<i32>,
}

impl SharedModelSummary {
    fn new(model: SharedModel, default_id: Option<SharedModelId>) -> Self {
        Self {
            id: model.id,
            name: model.name,
            connection: model.connection.into(),
            tasks: model.tasks,
            monthly_request_limit: model.monthly_request_limit,
            is_default: default_id == Some(model.id),
        }
    }
}

pub fn shared_model_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/shared-language-models", get(show_models).post(add_model))
        .route(
            "/shared-language-models/{shared_model_id}",
            put(change_model).delete(remove_model),
        )
        .route(
            "/shared-language-models/{shared_model_id}/default",
            put(make_default).delete(stop_being_default),
        )
        .route(
            "/users/{user_id}/shared-language-models/{shared_model_id}",
            put(allow_user).delete(refuse_user),
        )
}

async fn show_models(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
) -> ApplicationResult<Json<Vec<SharedModelSummary>>> {
    let models = find_shared_models(&state.database).await?;
    let default_id = find_default_model_id(&state.database).await?;
    Ok(Json(
        models
            .into_iter()
            .map(|model| SharedModelSummary::new(model, default_id))
            .collect(),
    ))
}

async fn add_model(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Json(request): Json<SharedModelRequest>,
) -> ApplicationResult<StatusCode> {
    let model = request.into_model(SharedModelId(Uuid::now_v7()), None)?;
    check_connection(&state, &model.connection).await?;
    insert_shared_model(&state.database, &model).await?;
    Ok(StatusCode::CREATED)
}

async fn change_model(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path(id): Path<SharedModelId>,
    Json(request): Json<SharedModelRequest>,
) -> ApplicationResult<StatusCode> {
    let previous = find_shared_models(&state.database)
        .await?
        .into_iter()
        .find(|model| model.id == id)
        .ok_or(ApplicationError::NotFound)?;
    let model = request.into_model(id, Some(previous.connection))?;
    check_connection(&state, &model.connection).await?;
    match update_shared_model(&state.database, &model).await? {
        SharedModelUpdate::Updated => {
            resume_paused_work(&state.database).await?;
            Ok(StatusCode::NO_CONTENT)
        }
        SharedModelUpdate::NotFound => Err(ApplicationError::NotFound),
    }
}

async fn remove_model(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path(id): Path<SharedModelId>,
) -> ApplicationResult<StatusCode> {
    delete_shared_model(&state.database, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn make_default(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path(id): Path<SharedModelId>,
) -> ApplicationResult<StatusCode> {
    match choose_default_model(&state.database, id).await? {
        DefaultChoice::Chosen => Ok(StatusCode::NO_CONTENT),
        DefaultChoice::NotSuitable => Err(ApplicationError::SharedModelNotForTask),
    }
}

async fn stop_being_default(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path(id): Path<SharedModelId>,
) -> ApplicationResult<StatusCode> {
    clear_default_model(&state.database, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn allow_user(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path((user_id, id)): Path<(UserId, SharedModelId)>,
    Json(request): Json<AccessRequest>,
) -> ApplicationResult<StatusCode> {
    let limit = request
        .monthly_request_limit
        .map(require_limit)
        .transpose()?;
    match grant_access(&state.database, user_id, id, limit).await? {
        AccessGrant::Granted => {
            resume_paused_work(&state.database).await?;
            Ok(StatusCode::NO_CONTENT)
        }
        AccessGrant::NotFound => Err(ApplicationError::NotFound),
    }
}

async fn refuse_user(
    State(state): State<ApplicationState>,
    _: AuthenticatedAdministrator,
    Path((user_id, id)): Path<(UserId, SharedModelId)>,
) -> ApplicationResult<StatusCode> {
    withdraw_access(&state.database, user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
