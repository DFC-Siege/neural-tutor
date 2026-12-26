use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, post, put},
};
use serde::Deserialize;

use super::{
    chapter::{ChapterEdit, ChapterId, save_edited_chapters},
    learning_plan::{LearningWish, delete_learning_plan},
    planning::plan_subject,
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    knowledge_graph::subject::{SubjectId, SubjectTitle},
    learning::{exploration::open_chapter, routes::SubjectReference},
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

#[derive(Deserialize)]
struct PlanRequest {
    title: String,
    wish: String,
}

#[derive(Deserialize)]
struct ChaptersRequest {
    chapters: Vec<ChapterEdit>,
}

pub fn learning_plan_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/learning-plans", post(create_plan))
        .route("/subjects/{subject_id}/learning-plan", delete(remove_plan))
        .route(
            "/subjects/{subject_id}/learning-plan/chapters",
            put(edit_chapters),
        )
        .route(
            "/subjects/{subject_id}/chapters/{chapter_id}/lesson",
            post(teach_chapter),
        )
}

async fn create_plan(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(request): Json<PlanRequest>,
) -> ApplicationResult<Json<SubjectReference>> {
    let title = SubjectTitle::parse(&request.title)?;
    let wish = LearningWish::parse(&request.wish)?;
    let subject_id = plan_subject(&state, authenticated_user.user_id, &title, &wish).await?;
    Ok(Json(SubjectReference { subject_id }))
}

async fn remove_plan(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<StatusCode> {
    delete_learning_plan(&state.database, authenticated_user.user_id, subject_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn edit_chapters(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
    Json(request): Json<ChaptersRequest>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    save_edited_chapters(&state.database, user_id, subject_id, &request.chapters).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn teach_chapter(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path((subject_id, chapter_id)): Path<(SubjectId, ChapterId)>,
) -> ApplicationResult<StatusCode> {
    open_chapter(&state, authenticated_user.user_id, subject_id, chapter_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
