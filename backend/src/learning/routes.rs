use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::StatusCode,
    routing::{delete, get, post},
};
use serde::{Deserialize, Serialize};

use super::{
    exploration::ask_about_subject,
    inquiry::InquiryId,
    introduction::{Introduction, IntroductionApproach, introduce_subject},
    lessons::custom_tool_use::{CustomToolUse, ToolUseSelection, find_custom_tool_uses},
    lessons::lesson_exercise::{LessonExerciseId, attempt_exercise},
    lessons::saved_lesson::SavedLesson,
    question::Question,
    removal::{delete_subject, remove_source_from_subject},
    subject_details::{SubjectDetails, load_subject_details},
    subject_sorting::sort_subjects,
};
use crate::{
    accounts::authenticated_user::AuthenticatedUser,
    custom_tools::custom_tool::CustomToolId,
    exercises::{answer_checking::ExerciseAnswer, grading::Grade},
    knowledge_graph::subject::{SubjectId, SubjectTitle},
    learning::question_attachments::{
        AttachmentRequest, MAXIMUM_QUESTION_BYTES, QuestionAttachments,
    },
    server::{application_error::ApplicationResult, application_state::ApplicationState},
    sources::source::SourceId,
};

#[derive(Deserialize)]
struct IntroductionRequest {
    title: String,
    #[serde(default)]
    approach: IntroductionApproach,
    #[serde(flatten)]
    attachments: AttachmentRequest,
}

#[derive(Deserialize)]
struct InquiryRequest {
    question: String,
    parent_inquiry_id: Option<InquiryId>,
    #[serde(flatten)]
    attachments: AttachmentRequest,
}

#[derive(Serialize)]
pub struct SubjectReference {
    pub subject_id: SubjectId,
}

#[derive(Serialize)]
struct IntroducedSubject {
    subject_id: SubjectId,
    new_lesson: Option<NewLesson>,
}

#[derive(Serialize)]
struct NewLesson {
    inquiry_id: InquiryId,
    video_would_help: bool,
}

#[derive(Serialize)]
struct InquiryReference {
    inquiry_id: InquiryId,
}

#[derive(Deserialize)]
struct AttemptRequest {
    answer: ExerciseAnswer,
}

#[derive(Serialize)]
struct SortedSubjects {
    sorted_count: usize,
}

pub fn learning_routes() -> Router<ApplicationState> {
    Router::new()
        .route("/custom-tools/{tool_id}/uses", get(show_uses_of_tool))
        .route(
            "/subjects",
            post(introduce_new_subject).layer(DefaultBodyLimit::max(MAXIMUM_QUESTION_BYTES)),
        )
        .route("/subjects/classifications", post(classify_subjects))
        .route(
            "/subjects/{subject_id}",
            get(show_subject).delete(remove_subject),
        )
        .route(
            "/subjects/{subject_id}/sources/{source_id}",
            delete(remove_source),
        )
        .route(
            "/subjects/{subject_id}/custom-tools",
            get(show_custom_tools),
        )
        .route(
            "/subjects/{subject_id}/inquiries",
            post(ask_question_about_subject).layer(DefaultBodyLimit::max(MAXIMUM_QUESTION_BYTES)),
        )
        .route(
            "/lesson-exercises/{exercise_id}/attempts",
            post(answer_exercise),
        )
}

async fn classify_subjects(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
) -> ApplicationResult<Json<SortedSubjects>> {
    let sorted_count = sort_subjects(&state, authenticated_user.user_id).await?;
    Ok(Json(SortedSubjects { sorted_count }))
}

async fn show_subject(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<Json<SubjectDetails>> {
    let user_id = authenticated_user.user_id;
    let details = load_subject_details(&state.database, user_id, subject_id).await?;
    Ok(Json(details))
}

async fn remove_subject(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<StatusCode> {
    delete_subject(&state.database, authenticated_user.user_id, subject_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_source(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path((subject_id, source_id)): Path<(SubjectId, SourceId)>,
) -> ApplicationResult<StatusCode> {
    let user_id = authenticated_user.user_id;
    remove_source_from_subject(&state.database, user_id, subject_id, source_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn show_custom_tools(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
) -> ApplicationResult<Json<Vec<CustomToolUse>>> {
    let user_id = authenticated_user.user_id;
    let selection = ToolUseSelection::OfSubject(subject_id);
    let tool_uses = find_custom_tool_uses(&state.database, user_id, selection).await?;
    Ok(Json(tool_uses))
}

async fn show_uses_of_tool(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(tool_id): Path<CustomToolId>,
) -> ApplicationResult<Json<Vec<CustomToolUse>>> {
    let user_id = authenticated_user.user_id;
    let selection = ToolUseSelection::OfTool(tool_id);
    let tool_uses = find_custom_tool_uses(&state.database, user_id, selection).await?;
    Ok(Json(tool_uses))
}

async fn introduce_new_subject(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Json(request): Json<IntroductionRequest>,
) -> ApplicationResult<Json<IntroducedSubject>> {
    let user_id = authenticated_user.user_id;
    let title = SubjectTitle::parse(&request.title)?;
    let database = &state.database;
    let attachments = QuestionAttachments::receive(database, user_id, &request.attachments).await?;
    let introduction =
        introduce_subject(&state, user_id, &title, request.approach, &attachments).await?;
    Ok(Json(match introduction {
        Introduction::AlreadyTaught(subject_id) => IntroducedSubject {
            subject_id,
            new_lesson: None,
        },
        Introduction::NewLesson(saved_lesson) => IntroducedSubject {
            subject_id: saved_lesson.subject_id,
            new_lesson: Some(NewLesson {
                inquiry_id: saved_lesson.inquiry_id,
                video_would_help: saved_lesson.video_would_help,
            }),
        },
    }))
}

async fn ask_question_about_subject(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(subject_id): Path<SubjectId>,
    Json(request): Json<InquiryRequest>,
) -> ApplicationResult<(StatusCode, Json<InquiryReference>)> {
    let question = Question::parse(&request.question)?;
    let user_id = authenticated_user.user_id;
    let attachments =
        QuestionAttachments::receive(&state.database, user_id, &request.attachments).await?;
    let SavedLesson { inquiry_id, .. } = ask_about_subject(
        &state,
        user_id,
        subject_id,
        &question,
        request.parent_inquiry_id,
        &attachments,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(InquiryReference { inquiry_id })))
}

async fn answer_exercise(
    State(state): State<ApplicationState>,
    authenticated_user: AuthenticatedUser,
    Path(exercise_id): Path<LessonExerciseId>,
    Json(request): Json<AttemptRequest>,
) -> ApplicationResult<Json<Grade>> {
    let user_id = authenticated_user.user_id;
    let grade = attempt_exercise(&state, user_id, exercise_id, request.answer).await?;
    Ok(Json(grade))
}
