use std::collections::HashMap;

use serde::Serialize;
use sqlx::{PgConnection, PgPool};

use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    learning::{inquiry::InquiryId, plan::chapter::ChapterId},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TeachingPlace {
    Chapter {
        subject_id: SubjectId,
        chapter_id: ChapterId,
    },
    Lesson {
        subject_id: SubjectId,
        chapter_id: Option<ChapterId>,
        inquiry_id: InquiryId,
    },
}

impl TeachingPlace {
    pub fn subject_id(self) -> SubjectId {
        match self {
            Self::Chapter { subject_id, .. } | Self::Lesson { subject_id, .. } => subject_id,
        }
    }
}

pub async fn find_subjects_taught_elsewhere(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<HashMap<SubjectId, TeachingPlace>> {
    let chapters = sqlx::query!(
        r#"
        SELECT
            teaching_places.subject_id AS "subject_id: SubjectId",
            chapters.subject_id AS "teaching_subject_id: SubjectId",
            chapters.id AS "chapter_id: ChapterId"
        FROM teaching_places
        JOIN chapters ON chapters.id = teaching_places.chapter_id
        WHERE teaching_places.user_id = $1
            AND NOT EXISTS (
                SELECT FROM inquiries WHERE inquiries.subject_id = teaching_places.subject_id
            )
            AND NOT EXISTS (
                SELECT FROM learning_plans
                WHERE learning_plans.subject_id = teaching_places.subject_id
            )
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await?
    .into_iter()
    .map(|row| {
        let place = TeachingPlace::Chapter {
            subject_id: row.teaching_subject_id,
            chapter_id: row.chapter_id,
        };
        (row.subject_id, place)
    });
    let lessons = sqlx::query!(
        r#"
        SELECT
            teaching_places.subject_id AS "subject_id: SubjectId",
            lessons.subject_id AS "teaching_subject_id: SubjectId",
            lessons.chapter_id AS "chapter_id: ChapterId",
            lessons.id AS "inquiry_id: InquiryId"
        FROM teaching_places
        JOIN inquiries AS lessons ON lessons.id = teaching_places.inquiry_id
        WHERE teaching_places.user_id = $1
            AND NOT EXISTS (
                SELECT FROM inquiries WHERE inquiries.subject_id = teaching_places.subject_id
            )
            AND NOT EXISTS (
                SELECT FROM learning_plans
                WHERE learning_plans.subject_id = teaching_places.subject_id
            )
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await?
    .into_iter()
    .map(|row| {
        let place = TeachingPlace::Lesson {
            subject_id: row.teaching_subject_id,
            chapter_id: row.chapter_id,
            inquiry_id: row.inquiry_id,
        };
        (row.subject_id, place)
    });
    Ok(chapters.chain(lessons).collect())
}

pub async fn still_exists(
    database: &mut PgConnection,
    user_id: UserId,
    place: TeachingPlace,
) -> sqlx::Result<bool> {
    let found_id = match place {
        TeachingPlace::Chapter { chapter_id, .. } => {
            sqlx::query_scalar!(
                "SELECT id FROM chapters WHERE user_id = $1 AND id = $2 FOR KEY SHARE",
                user_id.0,
                chapter_id.0,
            )
            .fetch_optional(database)
            .await?
        }
        TeachingPlace::Lesson { inquiry_id, .. } => {
            sqlx::query_scalar!(
                "SELECT id FROM inquiries WHERE user_id = $1 AND id = $2 FOR KEY SHARE",
                user_id.0,
                inquiry_id.0,
            )
            .fetch_optional(database)
            .await?
        }
    };
    Ok(found_id.is_some())
}

pub async fn insert_teaching_place(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    place: TeachingPlace,
) -> sqlx::Result<()> {
    let (chapter_id, inquiry_id) = match place {
        TeachingPlace::Chapter { chapter_id, .. } => (Some(chapter_id.0), None),
        TeachingPlace::Lesson { inquiry_id, .. } => (None, Some(inquiry_id.0)),
    };
    sqlx::query!(
        r#"
        INSERT INTO teaching_places (subject_id, user_id, chapter_id, inquiry_id)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT DO NOTHING
        "#,
        subject_id.0,
        user_id.0,
        chapter_id,
        inquiry_id,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn refer_to_lessons_instead_of_chapters(
    database: &mut PgConnection,
    user_id: UserId,
    teaching_subject_id: SubjectId,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        UPDATE teaching_places
        SET chapter_id = NULL, inquiry_id = lessons.id
        FROM inquiries AS lessons
        WHERE teaching_places.user_id = $1
            AND lessons.user_id = $1
            AND lessons.subject_id = $2
            AND lessons.parent_inquiry_id IS NULL
            AND lessons.chapter_id = teaching_places.chapter_id
        "#,
        user_id.0,
        teaching_subject_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
