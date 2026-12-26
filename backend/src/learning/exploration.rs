use super::{
    inquiry::{Inquiry, InquiryId, Question, find_inquiry_chain},
    lesson::Lesson,
    prompt::{LessonContext, build_lesson_prompt},
    saved_lesson::{AnsweredQuestion, SavedLesson, save_lesson},
    tutor_instructions::find_tutor_instructions,
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::{
        category::find_category_paths,
        subject::{
            Subject, SubjectId, SubjectTitle, find_recent_subject_titles, find_subject_by_id,
            find_subject_by_title,
        },
    },
    language_models::language_model::LanguageModel,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
    sources::{lookup::gather_passages, passage::Passage},
};

const MAXIMUM_KNOWN_SUBJECTS_IN_PROMPT: i64 = 500;

struct LessonRequest<'a> {
    subject_title: &'a SubjectTitle,
    subject: Option<&'a Subject>,
    question: &'a Question,
    previous_inquiries: &'a [Inquiry],
}

struct PreparedLesson {
    lesson: Lesson,
    passages: Vec<Passage>,
}

pub async fn introduce_subject(
    state: &ApplicationState,
    user_id: UserId,
    requested_title: &SubjectTitle,
) -> ApplicationResult<SavedLesson> {
    let database = &state.database;
    let subject = find_subject_by_title(database, user_id, requested_title).await?;
    let request = LessonRequest {
        subject_title: requested_title,
        subject: subject.as_ref(),
        question: &Question::introduction(),
        previous_inquiries: &[],
    };
    let PreparedLesson { lesson, passages } = prepare_lesson(state, user_id, request).await?;

    let canonical_title = match subject {
        Some(subject) => subject.title,
        None => {
            SubjectTitle::parse(&lesson.subject_title).unwrap_or_else(|| requested_title.clone())
        }
    };
    let question = match canonical_title.is_same_title_as(requested_title) {
        true => Question::introduction(),
        false => Question::from_subject_title(requested_title),
    };
    let answered_question = AnsweredQuestion {
        subject_title: &canonical_title,
        question: &question,
        parent_inquiry_id: None,
        passages: &passages,
        lesson: &lesson,
    };
    Ok(save_lesson(database, user_id, answered_question).await?)
}

pub async fn ask_about_subject(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
    question: &Question,
    parent_inquiry_id: Option<InquiryId>,
) -> ApplicationResult<SavedLesson> {
    let database = &state.database;
    let subject = find_subject_by_id(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let previous_inquiries = match parent_inquiry_id {
        Some(inquiry_id) => find_inquiry_chain(database, user_id, subject_id, inquiry_id).await?,
        None => Vec::new(),
    };
    if parent_inquiry_id.is_some() && previous_inquiries.is_empty() {
        return Err(ApplicationError::NotFound);
    }
    let request = LessonRequest {
        subject_title: &subject.title,
        subject: Some(&subject),
        question,
        previous_inquiries: &previous_inquiries,
    };
    let PreparedLesson { lesson, passages } = prepare_lesson(state, user_id, request).await?;
    let answered_question = AnsweredQuestion {
        subject_title: &subject.title,
        question,
        parent_inquiry_id,
        passages: &passages,
        lesson: &lesson,
    };
    Ok(save_lesson(database, user_id, answered_question).await?)
}

async fn prepare_lesson(
    state: &ApplicationState,
    user_id: UserId,
    request: LessonRequest<'_>,
) -> ApplicationResult<PreparedLesson> {
    let database = &state.database;
    let LessonRequest {
        subject_title,
        subject,
        question,
        previous_inquiries,
    } = request;
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let known_subject_titles =
        find_recent_subject_titles(database, user_id, MAXIMUM_KNOWN_SUBJECTS_IN_PROMPT).await?;
    let known_category_paths = find_category_paths(database, user_id).await?;
    let passages =
        gather_passages(state, user_id, subject_title, subject, question.as_str()).await?;

    let prompt = build_lesson_prompt(LessonContext {
        instructions: find_tutor_instructions(database, user_id)
            .await?
            .into_text(),
        subject_title,
        question,
        previous_inquiries,
        known_subject_titles: &known_subject_titles,
        known_category_paths: &known_category_paths,
        passages: &passages,
    });
    let lesson = language_model.request_answer(prompt).await?;
    Ok(PreparedLesson { lesson, passages })
}
