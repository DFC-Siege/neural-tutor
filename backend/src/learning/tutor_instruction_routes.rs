use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::{Deserialize, Serialize};

use super::tutor_instructions::{
    TutorInstructions, find_tutor_instructions, reset_tutor_instructions, save_tutor_instructions,
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Serialize)]
struct TutorInstructionsResponse {
    instructions: TutorInstructions,
}

#[derive(Deserialize)]
struct TutorInstructionsRequest {
    instructions: String,
}

pub fn tutor_instruction_routes() -> Router<ApplicationState> {
    Router::new().route(
        "/tutor-instructions",
        get(show_tutor_instructions)
            .put(change_tutor_instructions)
            .delete(remove_tutor_instructions),
    )
}

async fn show_tutor_instructions(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<TutorInstructionsResponse>> {
    let user_id = authenticated_user.user_id;
    let instructions = find_tutor_instructions(&state.database, user_id).await?;
    Ok(Json(TutorInstructionsResponse { instructions }))
}

async fn change_tutor_instructions(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(request): Json<TutorInstructionsRequest>,
) -> ApplicationResult<StatusCode> {
    let instructions = TutorInstructions::parse(&request.instructions).ok_or(
        ApplicationError::InvalidInput("Use instructions of 1 to 20000 characters"),
    )?;
    save_tutor_instructions(&state.database, authenticated_user.user_id, &instructions).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_tutor_instructions(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<StatusCode> {
    reset_tutor_instructions(&state.database, authenticated_user.user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
