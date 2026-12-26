use sqlx::PgConnection;

use super::{
    inquiry::{Inquiry, InquiryId, NewInquiry, Question, find_inquiry_chain, insert_inquiry},
    lesson::{Lesson, RelatedSubject},
    prompt::{LessonContext, build_lesson_prompt},
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::{
        category::{find_category_paths, find_or_insert_category_path},
        connection::{SubjectConnection, insert_subject_connection},
        subject::{
            SubjectId, SubjectTitle, assign_category_to_uncategorized_subject,
            find_or_insert_subject, find_recent_subject_titles, find_subject_by_id,
            insert_or_update_subject,
        },
    },
    language_models::{
        connection::find_language_model_connection, providers::request_structured_answer,
    },
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

const MAXIMUM_KNOWN_SUBJECTS_IN_PROMPT: i64 = 500;
const MAXIMUM_CATEGORY_LEVELS: usize = 6;

pub struct SavedLesson {
    pub subject_id: SubjectId,
    pub inquiry_id: InquiryId,
}

pub async fn introduce_subject(
    state: &ApplicationState,
    user_id: UserId,
    title: &SubjectTitle,
) -> ApplicationResult<SavedLesson> {
    let question = Question::introduction();
    let lesson = request_lesson(state, user_id, title, &question, &[]).await?;
    save_lesson(state, user_id, title, &question, None, &lesson).await
}

pub async fn ask_about_subject(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
    question: &Question,
    parent_inquiry_id: Option<InquiryId>,
) -> ApplicationResult<SavedLesson> {
    let database = &state.database;
    let title = find_subject_by_id(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?
        .title;
    let previous_inquiries = match parent_inquiry_id {
        Some(inquiry_id) => {
            let chain = find_inquiry_chain(database, user_id, subject_id, inquiry_id).await?;
            if chain.is_empty() {
                return Err(ApplicationError::NotFound);
            }
            chain
        }
        None => Vec::new(),
    };
    let lesson = request_lesson(state, user_id, &title, question, &previous_inquiries).await?;
    save_lesson(state, user_id, &title, question, parent_inquiry_id, &lesson).await
}

async fn request_lesson(
    state: &ApplicationState,
    user_id: UserId,
    title: &SubjectTitle,
    question: &Question,
    previous_inquiries: &[Inquiry],
) -> ApplicationResult<Lesson> {
    let database = &state.database;
    let connection =
        find_language_model_connection(database, &state.configuration.encryption_key, user_id)
            .await?
            .ok_or(ApplicationError::LanguageModelNotConnected)?;
    let known_subject_titles =
        find_recent_subject_titles(database, user_id, MAXIMUM_KNOWN_SUBJECTS_IN_PROMPT).await?;
    let known_category_paths = find_category_paths(database, user_id).await?;

    let prompt = build_lesson_prompt(&LessonContext {
        subject_title: title,
        question,
        previous_inquiries,
        known_subject_titles: &known_subject_titles,
        known_category_paths: &known_category_paths,
    });
    let network_access = state.configuration.language_model_network_access;
    Ok(request_structured_answer(&connection, network_access, prompt).await?)
}

async fn save_lesson(
    state: &ApplicationState,
    user_id: UserId,
    title: &SubjectTitle,
    question: &Question,
    parent_inquiry_id: Option<InquiryId>,
    lesson: &Lesson,
) -> ApplicationResult<SavedLesson> {
    let mut transaction = state.database.begin().await?;

    let subject_id =
        insert_or_update_subject(&mut transaction, user_id, title, &lesson.subject_summary).await?;
    save_category(&mut transaction, user_id, subject_id, &lesson.category_path).await?;
    for related_subject in &lesson.related_subjects {
        save_related_subject(&mut transaction, user_id, subject_id, related_subject).await?;
    }
    let new_inquiry = NewInquiry {
        subject_id,
        parent_inquiry_id,
        question,
        explanation: &lesson.explanation,
        depth: lesson.depth,
    };
    let inquiry_id = insert_inquiry(&mut transaction, user_id, new_inquiry).await?;

    transaction.commit().await?;
    Ok(SavedLesson {
        subject_id,
        inquiry_id,
    })
}

async fn save_category(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    category_path: &[String],
) -> sqlx::Result<()> {
    let category_path: Vec<String> = category_path
        .iter()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .take(MAXIMUM_CATEGORY_LEVELS)
        .collect();
    match find_or_insert_category_path(database, user_id, &category_path).await? {
        Some(category_id) => {
            assign_category_to_uncategorized_subject(database, user_id, subject_id, category_id)
                .await
        }
        None => Ok(()),
    }
}

async fn save_related_subject(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    related_subject: &RelatedSubject,
) -> sqlx::Result<()> {
    let Some(title) = SubjectTitle::parse(&related_subject.title) else {
        return Ok(());
    };
    let related_subject_id =
        find_or_insert_subject(&mut *database, user_id, &title, &related_subject.summary).await?;
    if related_subject_id == subject_id {
        return Ok(());
    }
    let connection = SubjectConnection {
        from_subject_id: subject_id,
        to_subject_id: related_subject_id,
        kind: related_subject.connection_kind,
    };
    insert_subject_connection(database, user_id, &connection).await
}
