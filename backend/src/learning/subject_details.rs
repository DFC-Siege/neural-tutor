use serde::Serialize;
use sqlx::PgPool;

use super::{
    inquiry::{Inquiry, find_inquiries_of_subject},
    lessons::citation::{Citation, find_citations_of_subject},
    lessons::lesson_exercise::{LessonExercise, find_exercises_of_subject},
    lessons::lesson_tool::{LessonTool, LessonToolKind, find_tools_of_subject},
    lessons::useful_tool::find_useful_tools,
    plan::learning_plan::{LearningPlan, find_learning_plan},
    related_subjects::subject_suggestion::{SubjectSuggestion, find_suggestions_of_subject},
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::{Subject, SubjectId, find_subject_by_id},
    server::application_error::{ApplicationError, ApplicationResult},
};

#[derive(Serialize)]
pub struct SubjectDetails {
    #[serde(flatten)]
    subject: Subject,
    plan: Option<LearningPlan>,
    useful_tools: Vec<LessonToolKind>,
    inquiries: Vec<InquiryDetails>,
    suggestions: Vec<SubjectSuggestion>,
}

#[derive(Serialize)]
struct InquiryDetails {
    #[serde(flatten)]
    inquiry: Inquiry,
    citations: Vec<Citation>,
    tools: Vec<LessonTool>,
    exercises: Vec<LessonExercise>,
}

pub async fn load_subject_details(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> ApplicationResult<SubjectDetails> {
    let subject = find_subject_by_id(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let inquiries = find_inquiries_of_subject(database, user_id, subject_id).await?;
    let mut citations = find_citations_of_subject(database, user_id, subject_id).await?;
    let mut tools = find_tools_of_subject(database, user_id, subject_id).await?;
    let mut exercises = find_exercises_of_subject(database, user_id, subject_id).await?;
    let inquiries = inquiries
        .into_iter()
        .map(|inquiry| InquiryDetails {
            exercises: exercises.remove(&inquiry.id).unwrap_or_default(),
            tools: tools.remove(&inquiry.id).unwrap_or_default(),
            citations: citations.remove(&inquiry.id).unwrap_or_default(),
            inquiry,
        })
        .collect();
    Ok(SubjectDetails {
        subject,
        plan: find_learning_plan(database, user_id, subject_id).await?,
        useful_tools: find_useful_tools(database, user_id, subject_id).await?,
        inquiries,
        suggestions: find_suggestions_of_subject(database, user_id, subject_id).await?,
    })
}
