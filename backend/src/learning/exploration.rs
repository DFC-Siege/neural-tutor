use serde::Serialize;

use super::{
    inquiry::{InquiryId, InquiryPlacement},
    inquiry_history::{find_previous_inquiries, find_recent_questions},
    lesson_preparation::{LessonRequest, PreparedLesson, prepare_lesson},
    lessons::saved_lesson::{AnsweredQuestion, SavedLesson, save_lesson},
    plan::{chapter::ChapterId, learning_plan::find_learning_plan, plan_position::PlanPosition},
    question::Question,
    question_attachments::QuestionAttachments,
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::{SubjectId, find_subject_by_id},
    language_models::language_model::LanguageModel,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

#[derive(Serialize)]
pub struct TaughtChapter {
    video_would_help: bool,
}

pub async fn ask_about_subject(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
    question: &Question,
    parent_inquiry_id: Option<InquiryId>,
    attachments: &QuestionAttachments,
) -> ApplicationResult<SavedLesson> {
    let database = &state.database;
    let subject = find_subject_by_id(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let previous_inquiries =
        find_previous_inquiries(database, user_id, subject_id, parent_inquiry_id).await?;
    let current_chapter_id = previous_inquiries
        .last()
        .and_then(|inquiry| inquiry.chapter_id);
    let plan = find_learning_plan(database, user_id, subject_id).await?;
    let current_chapter = plan
        .as_ref()
        .zip(current_chapter_id)
        .and_then(|(plan, chapter_id)| plan.find_chapter(chapter_id));
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let request = LessonRequest {
        subject_title: &subject.title,
        subject: Some(&subject),
        question,
        previous_inquiries: &previous_inquiries,
        plan: plan
            .as_ref()
            .zip(current_chapter)
            .map(|(plan, chapter)| PlanPosition::QuestionInChapter { plan, chapter }),
        attachments,
    };
    let PreparedLesson {
        lesson,
        passages,
        known_places,
    } = prepare_lesson(state, user_id, &language_model, request).await?;
    let answered_question = AnsweredQuestion {
        subject_title: &subject.title,
        question,
        placement: parent_inquiry_id.into(),
        passages: &passages,
        lesson: &lesson,
        known_places: &known_places,
        attachments,
    };
    Ok(save_lesson(database, user_id, answered_question).await?)
}

pub async fn open_chapter(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
    chapter_id: ChapterId,
) -> ApplicationResult<TaughtChapter> {
    let database = &state.database;
    let subject = find_subject_by_id(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let plan = find_learning_plan(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let chapter = plan
        .find_chapter(chapter_id)
        .ok_or(ApplicationError::NotFound)?;
    if chapter.has_lesson {
        return Ok(TaughtChapter {
            video_would_help: false,
        });
    }
    let earlier_questions = find_recent_questions(database, user_id, subject_id).await?;
    let question = Question::parse(&chapter.title)?;
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let request = LessonRequest {
        subject_title: &subject.title,
        subject: Some(&subject),
        question: &question,
        previous_inquiries: &[],
        plan: Some(PlanPosition::ChapterLesson {
            plan: &plan,
            chapter,
            subject_summary: &subject.summary,
            earlier_questions: &earlier_questions,
        }),
        attachments: &QuestionAttachments::default(),
    };
    let PreparedLesson {
        lesson,
        passages,
        known_places,
    } = prepare_lesson(state, user_id, &language_model, request).await?;
    let answered_question = AnsweredQuestion {
        subject_title: &subject.title,
        question: &question,
        placement: InquiryPlacement::Chapter(chapter_id),
        passages: &passages,
        lesson: &lesson,
        known_places: &known_places,
        attachments: &QuestionAttachments::default(),
    };
    let SavedLesson {
        video_would_help, ..
    } = save_lesson(database, user_id, answered_question).await?;
    Ok(TaughtChapter { video_would_help })
}
