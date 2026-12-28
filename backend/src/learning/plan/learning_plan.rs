use serde::Serialize;
use sqlx::{PgConnection, PgPool};

use super::chapter::{Chapter, ChapterId, find_chapters};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    learning::related_subjects::teaching_place::refer_to_lessons_instead_of_chapters,
    privacy::private::Private,
    server::application_error::{ApplicationError, ApplicationResult},
};

const MAXIMUM_WISH_CHARACTERS: usize = 4_000;

pub struct LearningWish(String);

#[derive(Serialize)]
pub struct LearningPlan {
    pub wish: String,
    pub approach: String,
    pub chapters: Vec<Chapter>,
}

impl LearningWish {
    pub fn parse(wish: &str) -> ApplicationResult<Self> {
        let wish = wish.trim();
        (wish.chars().count() <= MAXIMUM_WISH_CHARACTERS)
            .then(|| Self(wish.to_owned()))
            .ok_or(ApplicationError::InvalidInput(
                "Describe what you want in at most 4000 characters",
            ))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl LearningPlan {
    pub fn find_chapter(&self, chapter_id: ChapterId) -> Option<&Chapter> {
        self.chapters
            .iter()
            .find(|chapter| chapter.id == chapter_id)
    }
}

pub async fn find_learning_plan(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Option<LearningPlan>> {
    let Some(plan) = sqlx::query!(
        r#"
        SELECT wish AS "wish: Private<String>", approach AS "approach: Private<String>"
        FROM learning_plans
        WHERE user_id = $1 AND subject_id = $2
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_optional(database)
    .await?
    else {
        return Ok(None);
    };
    Ok(Some(LearningPlan {
        wish: plan.wish.0,
        approach: plan.approach.0,
        chapters: find_chapters(database, user_id, subject_id).await?,
    }))
}

pub async fn insert_or_update_learning_plan(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    wish: &LearningWish,
    approach: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO learning_plans (user_id, subject_id, wish, approach)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (subject_id)
        DO UPDATE SET wish = excluded.wish, approach = excluded.approach
        "#,
        user_id.0,
        subject_id.0,
        Private(wish.as_str()) as _,
        Private(approach) as _,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn delete_learning_plan(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> ApplicationResult<()> {
    let mut transaction = database.begin().await?;
    refer_to_lessons_instead_of_chapters(&mut transaction, user_id, subject_id).await?;
    let result = sqlx::query!(
        "DELETE FROM learning_plans WHERE user_id = $1 AND subject_id = $2",
        user_id.0,
        subject_id.0,
    )
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    match result.rows_affected() {
        0 => Err(ApplicationError::NotFound),
        _ => Ok(()),
    }
}
