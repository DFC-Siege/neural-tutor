use axum::{Json, Router, extract::State, routing::get};

use super::knowledge_overview::{KnowledgeOverview, load_knowledge_overview};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

pub fn overview_routes() -> Router<ApplicationState> {
    Router::new().route("/knowledge-overview", get(show_knowledge_overview))
}

async fn show_knowledge_overview(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<KnowledgeOverview>> {
    let overview = load_knowledge_overview(&state.database, authenticated_user.user_id).await?;
    Ok(Json(overview))
}
