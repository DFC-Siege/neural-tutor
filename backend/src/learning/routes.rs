use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

use super::{
    exploration::{SavedLesson, ask_about_subject, introduce_subject},
    inquiry::{Inquiry, InquiryId, Question, find_inquiries_of_subject},
    overview::{KnowledgeOverview, load_knowledge_overview},
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    knowledge_graph::subject::{
        Subject, SubjectId, SubjectTitle, find_subject_by_id, find_subject_by_title,
    },
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Deserialize)]
struct IntroductionRequest {
    title: String,
}

#[derive(Deserialize)]
struct InquiryRequest {
    question: String,
    parent_inquiry_id: Option<InquiryId>,
}

#[derive(Serialize)]
struct SubjectReference {
    subject_id: SubjectId,
}

#[derive(Serialize)]
struct InquiryReference {
    inquiry_id: InquiryId,
}

#[derive(Serialize)]
struct SubjectDetails {
    #[serde(flatten)]
    subject: Subject,
    inquiries: Vec<Inquiry>,
}

pub fn learning_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/knowledge-overview", get(show_knowledge_overview))
        .route("/subjects", post(introduce_new_subject))
        .route("/subjects/{subject_id}", get(show_subject))
        .route(
            "/subjects/{subject_id}/inquiries",
            post(ask_question_about_subject),
        )
}

async fn show_knowledge_overview(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<KnowledgeOverview>> {
    let overview = load_knowledge_overview(&state.database, authenticated_user.user_id).await?;
    Ok(Json(overview))
}

async fn show_subject(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<Json<SubjectDetails>> {
    let user_id = authenticated_user.user_id;
    let subject = find_subject_by_id(&state.database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let inquiries = find_inquiries_of_subject(&state.database, user_id, subject_id).await?;
    Ok(Json(SubjectDetails { subject, inquiries }))
}

async fn introduce_new_subject(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(request): Json<IntroductionRequest>,
) -> ApplicationResult<Json<SubjectReference>> {
    let user_id = authenticated_user.user_id;
    let title = SubjectTitle::parse(&request.title).ok_or(ApplicationError::InvalidInput(
        "Use a subject title of 1 to 200 characters",
    ))?;

    if let Some(subject) = find_subject_by_title(&state.database, user_id, &title).await? {
        let inquiries = find_inquiries_of_subject(&state.database, user_id, subject.id).await?;
        if !inquiries.is_empty() {
            return Ok(Json(SubjectReference {
                subject_id: subject.id,
            }));
        }
    }

    let SavedLesson { subject_id, .. } = introduce_subject(&state, user_id, &title).await?;
    Ok(Json(SubjectReference { subject_id }))
}

async fn ask_question_about_subject(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
    Json(request): Json<InquiryRequest>,
) -> ApplicationResult<(StatusCode, Json<InquiryReference>)> {
    let question = Question::parse(&request.question).ok_or(ApplicationError::InvalidInput(
        "Use a question of 1 to 2000 characters",
    ))?;
    let SavedLesson { inquiry_id, .. } = ask_about_subject(
        &state,
        authenticated_user.user_id,
        subject_id,
        &question,
        request.parent_inquiry_id,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(InquiryReference { inquiry_id })))
}
