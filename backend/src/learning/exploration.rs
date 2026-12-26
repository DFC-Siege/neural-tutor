use sqlx::PgPool;

use super::{
    inquiry::{Inquiry, InquiryId, Question, find_previous_inquiries},
    lesson::{Lesson, LessonKind},
    prompt::{LessonContext, build_lesson_prompt},
    requested_subject::{RequestedSubject, interpret_request},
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
        configuration::AutomaticSources,
    },
    sources::{
        lookup::{LookupTopic, gather_passages},
        passage::Passage,
    },
    vocabulary::word::count_words_of_subject,
};

const MAXIMUM_KNOWN_SUBJECTS_IN_PROMPT: i64 = 500;

struct LessonRequest<'a> {
    subject_title: &'a SubjectTitle,
    subject: Option<&'a Subject>,
    question: &'a Question,
    previous_inquiries: &'a [Inquiry],
    lesson_kind: LessonKind,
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
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let requested_subject = find_subject_by_title(database, user_id, requested_title).await?;
    let RequestedSubject { title, lesson_kind } =
        interpret_request(&language_model, requested_title).await?;
    let (subject_title, subject) = match requested_subject {
        Some(subject) => (subject.title.clone(), Some(subject)),
        None => {
            let subject = find_subject_by_title(database, user_id, &title).await?;
            (title, subject)
        }
    };
    let request = LessonRequest {
        subject_title: &subject_title,
        subject: subject.as_ref(),
        question: &Question::from_request(requested_title, &subject_title, lesson_kind),
        previous_inquiries: &[],
        lesson_kind,
    };
    let PreparedLesson { lesson, passages } =
        prepare_lesson(state, user_id, &language_model, request).await?;

    let canonical_title = match subject {
        Some(subject) => subject.title,
        None => SubjectTitle::parse(&lesson.subject_title).unwrap_or(subject_title),
    };
    let question = Question::from_request(requested_title, &canonical_title, lesson_kind);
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
    let previous_inquiries =
        find_previous_inquiries(database, user_id, subject_id, parent_inquiry_id).await?;
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let request = LessonRequest {
        subject_title: &subject.title,
        subject: Some(&subject),
        question,
        previous_inquiries: &previous_inquiries,
        lesson_kind: find_lesson_kind(database, user_id, subject_id).await?,
    };
    let PreparedLesson { lesson, passages } =
        prepare_lesson(state, user_id, &language_model, request).await?;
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
    language_model: &LanguageModel,
    request: LessonRequest<'_>,
) -> ApplicationResult<PreparedLesson> {
    let database = &state.database;
    let LessonRequest {
        subject_title,
        subject,
        question,
        previous_inquiries,
        lesson_kind,
    } = request;
    let known_subject_titles =
        find_recent_subject_titles(database, user_id, MAXIMUM_KNOWN_SUBJECTS_IN_PROMPT).await?;
    let known_category_paths = find_category_paths(database, user_id).await?;
    let automatic_sources = match lesson_kind {
        LessonKind::Explanation => state.configuration.automatic_sources,
        LessonKind::HumanLanguage => AutomaticSources::Disabled,
    };
    let topic = LookupTopic {
        title: subject_title,
        subject,
        question: question.as_str(),
    };
    let passages = gather_passages(state, user_id, topic, automatic_sources).await?;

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
        lesson_kind,
    });
    let lesson = language_model.request_answer(prompt).await?;
    Ok(PreparedLesson { lesson, passages })
}

async fn find_lesson_kind(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<LessonKind> {
    Ok(
        match count_words_of_subject(database, user_id, subject_id).await? {
            0 => LessonKind::Explanation,
            _ => LessonKind::HumanLanguage,
        },
    )
}
