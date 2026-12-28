use serde::Deserialize;
use sqlx::PgPool;

use super::{
    inquiry::{InquiryPlacement, find_inquiries_of_subject},
    lesson_preparation::{LessonRequest, PreparedLesson, prepare_lesson},
    lessons::saved_lesson::{AnsweredQuestion, SavedLesson, save_lesson},
    question::Question,
    question_attachments::QuestionAttachments,
    related_subjects::teaching_place::find_subjects_taught_elsewhere,
    requested_subject::{RequestedSubject, find_requested_subject},
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::{SubjectId, SubjectTitle, find_subject_by_title},
    language_models::language_model::LanguageModel,
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

#[derive(Default, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntroductionApproach {
    #[default]
    OpenKnownLessons,
    TeachSeparately,
}

pub enum Introduction {
    AlreadyTaught(SubjectId),
    NewLesson(SavedLesson),
}

pub async fn introduce_subject(
    state: &ApplicationState,
    user_id: UserId,
    requested_title: &SubjectTitle,
    approach: IntroductionApproach,
    attachments: &QuestionAttachments,
) -> ApplicationResult<Introduction> {
    let database = &state.database;
    if attachments.is_empty()
        && let Some(subject) = find_subject_by_title(database, user_id, requested_title).await?
        && (is_taught_elsewhere(database, user_id, subject.id, approach).await?
            || has_lessons(database, user_id, subject.id).await?)
    {
        return Ok(Introduction::AlreadyTaught(subject.id));
    }
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let RequestedSubject {
        title: subject_title,
        subject,
    } = find_requested_subject(
        database,
        user_id,
        &language_model,
        requested_title,
        attachments,
    )
    .await?;
    let question = Question::from_request(requested_title, &subject_title);
    if attachments.is_empty()
        && let Some(subject) = &subject
        && (is_taught_elsewhere(database, user_id, subject.id, approach).await?
            || is_answered(database, user_id, subject.id, &question).await?)
    {
        return Ok(Introduction::AlreadyTaught(subject.id));
    }
    let request = LessonRequest {
        subject_title: &subject_title,
        subject: subject.as_ref(),
        question: &question,
        previous_inquiries: &[],
        plan: None,
        attachments,
    };
    let PreparedLesson {
        lesson,
        passages,
        known_places,
    } = prepare_lesson(state, user_id, &language_model, request).await?;

    let canonical_title = match subject {
        Some(subject) => subject.title,
        None => SubjectTitle::parse(&lesson.subject_title).unwrap_or(subject_title),
    };
    let question = Question::from_request(requested_title, &canonical_title);
    let answered_question = AnsweredQuestion {
        subject_title: &canonical_title,
        question: &question,
        placement: InquiryPlacement::Introduction,
        passages: &passages,
        lesson: &lesson,
        known_places: &known_places,
        attachments,
    };
    let saved_lesson = save_lesson(database, user_id, answered_question).await?;
    Ok(Introduction::NewLesson(saved_lesson))
}

async fn is_taught_elsewhere(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    approach: IntroductionApproach,
) -> sqlx::Result<bool> {
    match approach {
        IntroductionApproach::OpenKnownLessons => {
            let subjects = find_subjects_taught_elsewhere(database, user_id).await?;
            Ok(subjects.contains_key(&subject_id))
        }
        IntroductionApproach::TeachSeparately => Ok(false),
    }
}

async fn has_lessons(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<bool> {
    let inquiries = find_inquiries_of_subject(database, user_id, subject_id).await?;
    Ok(!inquiries.is_empty())
}

async fn is_answered(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    question: &Question,
) -> sqlx::Result<bool> {
    let inquiries = find_inquiries_of_subject(database, user_id, subject_id).await?;
    Ok(inquiries
        .iter()
        .any(|inquiry| question.is_same_question_as(&inquiry.question)))
}
