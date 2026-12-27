use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::category::CategoryId;
use crate::{
    accounts::user::UserId,
    privacy::{content_key::calculate_fingerprint, private::Private},
    server::application_error::{ApplicationError, ApplicationResult},
};

const MAXIMUM_TITLE_CHARACTERS: usize = 200;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, sqlx::Type,
)]
#[sqlx(transparent)]
pub struct SubjectId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SubjectTitle(String);

impl From<Private<Self>> for SubjectTitle {
    fn from(title: Private<Self>) -> Self {
        title.0
    }
}

#[derive(Serialize)]
pub struct Subject {
    pub id: SubjectId,
    pub title: SubjectTitle,
    pub summary: String,
    pub category_id: Option<CategoryId>,
}

pub enum SubjectDeletion {
    Deleted,
    NotFound,
}

impl SubjectTitle {
    pub fn parse(title: &str) -> ApplicationResult<Self> {
        let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
        let has_valid_length = (1..=MAXIMUM_TITLE_CHARACTERS).contains(&title.chars().count());
        has_valid_length
            .then_some(Self(title))
            .ok_or(ApplicationError::InvalidInput(
                "Use a subject title of 1 to 200 characters",
            ))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_same_title_as(&self, other: &Self) -> bool {
        self.0.to_lowercase() == other.0.to_lowercase()
    }
}

pub fn fingerprint_title(title: &str) -> sqlx::Result<Vec<u8>> {
    calculate_fingerprint("subject", title)
}

pub async fn find_subjects(database: &PgPool, user_id: UserId) -> sqlx::Result<Vec<Subject>> {
    sqlx::query_as!(
        Subject,
        r#"
        SELECT
            id AS "id: SubjectId",
            title AS "title: Private<SubjectTitle>",
            summary AS "summary: Private<String>",
            category_id AS "category_id: CategoryId"
        FROM subjects
        WHERE user_id = $1
        ORDER BY created_at
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn find_subject_by_id(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Option<Subject>> {
    sqlx::query_as!(
        Subject,
        r#"
        SELECT
            id AS "id: SubjectId",
            title AS "title: Private<SubjectTitle>",
            summary AS "summary: Private<String>",
            category_id AS "category_id: CategoryId"
        FROM subjects
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_optional(database)
    .await
}

pub async fn find_subject_by_title(
    database: &PgPool,
    user_id: UserId,
    title: &SubjectTitle,
) -> sqlx::Result<Option<Subject>> {
    sqlx::query_as!(
        Subject,
        r#"
        SELECT
            id AS "id: SubjectId",
            title AS "title: Private<SubjectTitle>",
            summary AS "summary: Private<String>",
            category_id AS "category_id: CategoryId"
        FROM subjects
        WHERE user_id = $1 AND fingerprint = $2
        "#,
        user_id.0,
        fingerprint_title(title.as_str())?,
    )
    .fetch_optional(database)
    .await
}

pub async fn find_recent_subject_titles(
    database: &PgPool,
    user_id: UserId,
    maximum_count: i64,
) -> sqlx::Result<Vec<String>> {
    let titles = sqlx::query_scalar!(
        r#"
        SELECT title AS "title: Private<String>"
        FROM subjects
        WHERE user_id = $1
        ORDER BY created_at DESC
        LIMIT $2
        "#,
        user_id.0,
        maximum_count,
    )
    .fetch_all(database)
    .await?;
    Ok(titles.into_iter().map(String::from).collect())
}

pub async fn find_or_insert_subject(
    database: &mut PgConnection,
    user_id: UserId,
    title: &SubjectTitle,
    summary: &str,
) -> sqlx::Result<Subject> {
    sqlx::query_as!(
        Subject,
        r#"
        INSERT INTO subjects (id, user_id, title, summary, fingerprint)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (user_id, fingerprint) DO UPDATE SET title = subjects.title
        RETURNING
            id AS "id: SubjectId",
            title AS "title: Private<SubjectTitle>",
            summary AS "summary: Private<String>",
            category_id AS "category_id: CategoryId"
        "#,
        Uuid::now_v7(),
        user_id.0,
        Private(title.as_str()) as _,
        Private(summary) as _,
        fingerprint_title(title.as_str())?,
    )
    .fetch_one(database)
    .await
}

pub async fn insert_or_update_subject(
    database: &mut PgConnection,
    user_id: UserId,
    title: &SubjectTitle,
    summary: &str,
) -> sqlx::Result<Subject> {
    sqlx::query_as!(
        Subject,
        r#"
        INSERT INTO subjects (id, user_id, title, summary, fingerprint)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (user_id, fingerprint) DO UPDATE SET summary = excluded.summary
        RETURNING
            id AS "id: SubjectId",
            title AS "title: Private<SubjectTitle>",
            summary AS "summary: Private<String>",
            category_id AS "category_id: CategoryId"
        "#,
        Uuid::now_v7(),
        user_id.0,
        Private(title.as_str()) as _,
        Private(summary) as _,
        fingerprint_title(title.as_str())?,
    )
    .fetch_one(database)
    .await
}

pub async fn assign_category(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    category_id: CategoryId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE subjects SET category_id = $3 WHERE user_id = $1 AND id = $2",
        user_id.0,
        subject_id.0,
        category_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn delete_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<SubjectDeletion> {
    let result = sqlx::query!(
        "DELETE FROM subjects WHERE user_id = $1 AND id = $2",
        user_id.0,
        subject_id.0,
    )
    .execute(database)
    .await?;
    Ok(match result.rows_affected() {
        0 => SubjectDeletion::NotFound,
        _ => SubjectDeletion::Deleted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_whitespace_is_normalized() {
        let title = SubjectTitle::parse("  Quantum \n mechanics ").unwrap();
        assert_eq!(title.as_str(), "Quantum mechanics");
    }

    #[test]
    fn empty_and_oversized_titles_are_rejected() {
        assert!(SubjectTitle::parse("   ").is_err());
        assert!(SubjectTitle::parse(&"a".repeat(201)).is_err());
    }
}
