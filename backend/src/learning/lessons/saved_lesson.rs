use std::collections::HashSet;

use sqlx::{PgConnection, PgPool};

use super::{
    citation::{insert_citations, remove_unverified_markers, verify_citations},
    custom_tool_use::insert_custom_tools,
    lesson::Lesson,
    lesson_exercise::insert_exercises,
    lesson_tool::insert_tools,
    useful_tool::insert_useful_tools,
};
use crate::{
    accounts::user::UserId,
    knowledge_graph::{
        category::find_or_insert_category_path,
        subject::{SubjectId, SubjectTitle, assign_category, insert_or_update_subject},
    },
    learning::{
        inquiry::{InquiryId, InquiryPlacement, NewInquiry, find_chapter_lesson, insert_inquiry},
        question::Question,
        question_attachments::QuestionAttachments,
        question_file::insert_question_files,
        question_image::insert_question_images,
        related_subjects::{
            saved_relation::{TeachingPlaces, save_related_subject},
            subject_suggestion::connect_suggesting_subjects,
            teaching_place::TeachingPlace,
        },
    },
    practice::practice_card::insert_cards,
    sources::{
        attached_file::insert_attached_files,
        passage::{Passage, lock_existing_passages},
        source::link_source_to_subject,
        source_purpose::SourcePurpose,
    },
};

pub struct AnsweredQuestion<'a> {
    pub subject_title: &'a SubjectTitle,
    pub question: &'a Question,
    pub placement: InquiryPlacement,
    pub passages: &'a [Passage],
    pub lesson: &'a Lesson,
    pub known_places: &'a [TeachingPlace],
    pub attachments: &'a QuestionAttachments,
}

pub struct SavedLesson {
    pub subject_id: SubjectId,
    pub inquiry_id: InquiryId,
    pub video_would_help: bool,
}

pub async fn save_lesson(
    database: &PgPool,
    user_id: UserId,
    answered_question: AnsweredQuestion<'_>,
) -> sqlx::Result<SavedLesson> {
    let AnsweredQuestion {
        subject_title,
        question,
        placement,
        passages,
        lesson,
        known_places,
        attachments,
    } = answered_question;
    let mut transaction = database.begin().await?;
    lock_knowledge_graph(&mut transaction, user_id).await?;
    let attached_source_ids =
        insert_attached_files(&mut transaction, user_id, &attachments.files).await?;
    let existing_passage_ids = lock_existing_passages(&mut transaction, passages).await?;
    let mut citations = verify_citations(passages, &lesson.citations);
    citations.retain(|citation| existing_passage_ids.contains(&citation.passage_id));
    let explanation = remove_unverified_markers(&lesson.explanation, &citations);

    let subject = insert_or_update_subject(
        &mut transaction,
        user_id,
        subject_title,
        &lesson.subject_summary,
    )
    .await?;
    let subject_id = subject.id;
    connect_suggesting_subjects(&mut transaction, user_id, &subject).await?;
    if let InquiryPlacement::Chapter(chapter_id) = placement
        && let Some(inquiry_id) = find_chapter_lesson(&mut transaction, user_id, chapter_id).await?
    {
        return Ok(SavedLesson {
            subject_id,
            inquiry_id,
            video_would_help: false,
        });
    }
    if subject.category_id.is_none() || placement == InquiryPlacement::Introduction {
        save_category(&mut transaction, user_id, subject_id, &lesson.category_path).await?;
    }
    insert_cards(
        &mut transaction,
        user_id,
        subject_id,
        &lesson.practice_cards,
    )
    .await?;
    let new_inquiry = NewInquiry {
        subject_id,
        placement,
        question,
        explanation: &explanation,
        depth: lesson.depth,
    };
    let inquiry_id = insert_inquiry(&mut transaction, user_id, new_inquiry).await?;
    let places = TeachingPlaces {
        this_lesson: TeachingPlace::Lesson {
            subject_id,
            chapter_id: None,
            inquiry_id,
        },
        known: known_places,
    };
    for related_subject in &lesson.related_subjects {
        save_related_subject(
            &mut transaction,
            user_id,
            subject_id,
            related_subject,
            &places,
        )
        .await?;
    }
    insert_question_images(&mut transaction, user_id, inquiry_id, &attachments.images).await?;
    let files = &attachments.files;
    insert_question_files(
        &mut transaction,
        user_id,
        inquiry_id,
        files,
        &attached_source_ids,
    )
    .await?;
    insert_citations(&mut transaction, inquiry_id, &citations).await?;
    insert_tools(&mut transaction, user_id, inquiry_id, &lesson.tools).await?;
    insert_custom_tools(&mut transaction, user_id, inquiry_id, lesson).await?;
    let exercises = lesson.exercises.clone();
    insert_exercises(&mut transaction, user_id, inquiry_id, exercises).await?;
    insert_useful_tools(&mut transaction, user_id, subject_id, lesson).await?;

    let used_source_ids: HashSet<_> = passages
        .iter()
        .filter(|passage| {
            citations
                .iter()
                .any(|citation| citation.passage_id == passage.id)
        })
        .map(|passage| passage.source_id)
        .chain(attached_source_ids)
        .collect();
    for source_id in used_source_ids {
        link_source_to_subject(
            &mut transaction,
            user_id,
            subject_id,
            source_id,
            SourcePurpose::Explanation,
        )
        .await?;
    }

    transaction.commit().await?;
    Ok(SavedLesson {
        subject_id,
        inquiry_id,
        video_would_help: lesson.video_would_help,
    })
}

pub async fn lock_knowledge_graph(
    database: &mut PgConnection,
    user_id: UserId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "SELECT id FROM users WHERE id = $1 FOR NO KEY UPDATE",
        user_id.0,
    )
    .fetch_optional(database)
    .await?;
    Ok(())
}

pub async fn save_category(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    category_path: &[String],
) -> sqlx::Result<()> {
    match find_or_insert_category_path(database, user_id, category_path).await? {
        Some(category_id) => assign_category(database, user_id, subject_id, category_id).await,
        None => Ok(()),
    }
}
