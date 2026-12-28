use sqlx::PgPool;

use super::teaching_place::TeachingPlace;
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    learning::{inquiry::InquiryId, plan::chapter::ChapterId},
    privacy::private::Private,
};

const MAXIMUM_CHAPTERS: i64 = 60;
const MAXIMUM_LESSONS: i64 = 60;
const MAXIMUM_QUESTION_CHARACTERS: usize = 120;

pub struct KnownPlace {
    pub place: TeachingPlace,
    description: String,
}

pub async fn find_known_places(
    database: &PgPool,
    user_id: UserId,
    current_subject_id: Option<SubjectId>,
) -> sqlx::Result<Vec<KnownPlace>> {
    let current_subject_id = current_subject_id.map(|id| id.0);
    let chapters = sqlx::query!(
        r#"
        SELECT
            chapters.id AS "chapter_id: ChapterId",
            chapters.subject_id AS "subject_id: SubjectId",
            chapters.title AS "chapter_title: Private<String>",
            subjects.title AS "subject_title: Private<String>"
        FROM chapters
        JOIN subjects ON subjects.id = chapters.subject_id
        WHERE chapters.user_id = $1
        ORDER BY chapters.subject_id IS NOT DISTINCT FROM $2 DESC,
            subjects.created_at DESC, chapters.position
        LIMIT $3
        "#,
        user_id.0,
        current_subject_id,
        MAXIMUM_CHAPTERS,
    )
    .fetch_all(database)
    .await?
    .into_iter()
    .map(|row| KnownPlace {
        description: format!("{}, chapter: {}", row.subject_title.0, row.chapter_title.0),
        place: TeachingPlace::Chapter {
            subject_id: row.subject_id,
            chapter_id: row.chapter_id,
        },
    });
    let lessons = sqlx::query!(
        r#"
        SELECT
            inquiries.id AS "inquiry_id: InquiryId",
            inquiries.chapter_id AS "chapter_id: ChapterId",
            inquiries.subject_id AS "subject_id: SubjectId",
            inquiries.question AS "question: Private<String>",
            subjects.title AS "subject_title: Private<String>"
        FROM inquiries
        JOIN subjects ON subjects.id = inquiries.subject_id
        WHERE inquiries.user_id = $1
            AND (inquiries.chapter_id IS NULL OR inquiries.parent_inquiry_id IS NOT NULL)
        ORDER BY inquiries.subject_id IS NOT DISTINCT FROM $2 DESC, inquiries.created_at DESC
        LIMIT $3
        "#,
        user_id.0,
        current_subject_id,
        MAXIMUM_LESSONS,
    )
    .fetch_all(database)
    .await?
    .into_iter()
    .map(|row| KnownPlace {
        description: format!(
            "{}, lesson: {}",
            row.subject_title.0,
            shorten_question(&row.question.0)
        ),
        place: TeachingPlace::Lesson {
            subject_id: row.subject_id,
            chapter_id: row.chapter_id,
            inquiry_id: row.inquiry_id,
        },
    });
    Ok(chapters.chain(lessons).collect())
}

pub fn describe_known_places(places: &[KnownPlace]) -> String {
    places
        .iter()
        .zip(1..)
        .map(|(place, number)| format!("{number}. {}\n", place.description))
        .collect()
}

fn shorten_question(question: &str) -> String {
    let question = question.split_whitespace().collect::<Vec<_>>().join(" ");
    question.chars().take(MAXIMUM_QUESTION_CHARACTERS).collect()
}
