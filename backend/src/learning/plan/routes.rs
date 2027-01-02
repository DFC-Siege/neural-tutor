use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{post, put},
};
use serde::Deserialize;

use super::{
    chapter::{
        ChapterChange, ChapterEdit, ChapterId, ChapterState, change_chapter_state,
        save_edited_chapters,
    },
    learning_plan::{LearningWish, delete_learning_plan},
    next_directions::{NextDirection, suggest_next_directions},
    planning::{continue_in_new_plan, extend_plan, plan_requested_subject, plan_subject_again},
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    knowledge_graph::subject::{SubjectId, SubjectTitle},
    learning::{
        exploration::{TaughtChapter, open_chapter},
        routes::SubjectReference,
    },
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Deserialize)]
struct PlanRequest {
    title: String,
    wish: String,
}

#[derive(Deserialize)]
struct WishRequest {
    wish: String,
}

#[derive(Deserialize)]
struct StateRequest {
    state: ChapterState,
}

#[derive(Deserialize)]
struct ChaptersRequest {
    chapters: Vec<ChapterEdit>,
}

pub fn learning_plan_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/learning-plans", post(create_plan))
        .route(
            "/subjects/{subject_id}/learning-plan",
            put(change_plan).delete(remove_plan),
        )
        .route("/chapters/{chapter_id}/state", put(change_state))
        .route(
            "/subjects/{subject_id}/learning-plan/chapters",
            put(edit_chapters).post(add_chapters),
        )
        .route(
            "/subjects/{subject_id}/learning-plan/continuations",
            post(continue_plan),
        )
        .route(
            "/subjects/{subject_id}/learning-plan/next-directions",
            post(suggest_directions),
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
    let user_id = authenticated_user.user_id;
    let subject_id = plan_requested_subject(&state, user_id, &title, &wish).await?;
    Ok(Json(SubjectReference { subject_id }))
}

async fn change_plan(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
    Json(request): Json<WishRequest>,
) -> ApplicationResult<StatusCode> {
    let wish = LearningWish::parse(&request.wish)?;
    plan_subject_again(&state, authenticated_user.user_id, subject_id, &wish).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn change_state(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(chapter_id): Path<ChapterId>,
    Json(request): Json<StateRequest>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    let mut database = state.database.acquire().await?;
    match change_chapter_state(&mut database, user_id, chapter_id, request.state).await? {
        ChapterChange::Changed => Ok(StatusCode::NO_CONTENT),
        ChapterChange::NotFound => Err(ApplicationError::NotFound),
    }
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

async fn add_chapters(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
    Json(request): Json<PlanRequest>,
) -> ApplicationResult<StatusCode> {
    let title = SubjectTitle::parse(&request.title)?;
    let wish = LearningWish::parse(&request.wish)?;
    extend_plan(
        &state,
        authenticated_user.user_id,
        subject_id,
        &title,
        &wish,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn continue_plan(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(earlier_subject_id): Path<SubjectId>,
    Json(request): Json<PlanRequest>,
) -> ApplicationResult<Json<SubjectReference>> {
    let title = SubjectTitle::parse(&request.title)?;
    let wish = LearningWish::parse(&request.wish)?;
    let user_id = authenticated_user.user_id;
    let subject_id =
        continue_in_new_plan(&state, user_id, earlier_subject_id, &title, &wish).await?;
    Ok(Json(SubjectReference { subject_id }))
}

async fn suggest_directions(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<Json<Vec<NextDirection>>> {
    let user_id = authenticated_user.user_id;
    Ok(Json(
        suggest_next_directions(&state, user_id, subject_id).await?,
    ))
}

async fn teach_chapter(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path((subject_id, chapter_id)): Path<(SubjectId, ChapterId)>,
) -> ApplicationResult<Json<TaughtChapter>> {
    let user_id = authenticated_user.user_id;
    let taught_chapter = open_chapter(&state, user_id, subject_id, chapter_id).await?;
    Ok(Json(taught_chapter))
}
