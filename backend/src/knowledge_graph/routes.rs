use axum::{
    Router,
    extract::{Path, State},
    http::StatusCode,
    routing::delete,
};

use super::subject::{SubjectDeletion, SubjectId, delete_subject};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

pub fn knowledge_graph_routes() -> Router<ApplicationState> {
    Router::new().route("/subjects/{subject_id}", delete(remove_subject))
}

async fn remove_subject(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<StatusCode> {
    match delete_subject(&state.database, authenticated_user.user_id, subject_id).await? {
        SubjectDeletion::Deleted => Ok(StatusCode::NO_CONTENT),
        SubjectDeletion::NotFound => Err(ApplicationError::NotFound),
    }
}
