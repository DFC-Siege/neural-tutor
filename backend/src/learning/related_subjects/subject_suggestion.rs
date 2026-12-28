use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    accounts::user::UserId,
    knowledge_graph::{
        category::{CategoryId, find_or_insert_category_path},
        connection::{SubjectConnection, SubjectConnectionKind, insert_subject_connection},
        subject::{Subject, SubjectId, SubjectTitle, assign_category, find_or_insert_subject},
    },
    learning::lessons::{lesson::RelatedSubject, saved_lesson::lock_knowledge_graph},
    privacy::{fingerprint::fingerprint_title, private::Private},
    server::application_error::{ApplicationError, ApplicationResult},
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct SubjectSuggestionId(pub Uuid);

#[derive(Serialize)]
pub struct SubjectSuggestion {
    id: SubjectSuggestionId,
    title: String,
    summary: String,
    kind: SubjectConnectionKind,
}

pub async fn find_suggestions_of_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<SubjectSuggestion>> {
    sqlx::query_as!(
        SubjectSuggestion,
        r#"
        SELECT
            id AS "id: SubjectSuggestionId",
            title AS "title: Private<String>",
            summary AS "summary: Private<String>",
            kind AS "kind: SubjectConnectionKind"
        FROM subject_suggestions
        WHERE user_id = $1 AND from_subject_id = $2
        ORDER BY created_at, id
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn insert_suggestion(
    database: &mut PgConnection,
    user_id: UserId,
    from_subject_id: SubjectId,
    title: &SubjectTitle,
    suggestion: &RelatedSubject,
) -> sqlx::Result<()> {
    let category_id =
        find_or_insert_category_path(&mut *database, user_id, &suggestion.category_path).await?;
    sqlx::query!(
        r#"
        INSERT INTO subject_suggestions
            (id, user_id, from_subject_id, kind, title, summary, category_id, fingerprint)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        ON CONFLICT DO NOTHING
        "#,
        Uuid::now_v7(),
        user_id.0,
        from_subject_id.0,
        suggestion.connection_kind as SubjectConnectionKind,
        Private(title.as_str()) as _,
        Private(&suggestion.summary) as _,
        category_id.map(|id| id.0),
        fingerprint_title(title.as_str())?,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn accept_suggestion(
    database: &PgPool,
    user_id: UserId,
    suggestion_id: SubjectSuggestionId,
) -> ApplicationResult<SubjectId> {
    let mut transaction = database.begin().await?;
    lock_knowledge_graph(&mut transaction, user_id).await?;
    let subject = turn_into_subject(&mut transaction, user_id, suggestion_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    transaction.commit().await?;
    Ok(subject.id)
}

pub async fn turn_into_subject(
    database: &mut PgConnection,
    user_id: UserId,
    suggestion_id: SubjectSuggestionId,
) -> sqlx::Result<Option<Subject>> {
    let suggestion = sqlx::query!(
        r#"
        SELECT
            title AS "title: Private<SubjectTitle>",
            summary AS "summary: Private<String>",
            category_id AS "category_id: CategoryId"
        FROM subject_suggestions
        WHERE user_id = $1 AND id = $2
        "#,
        user_id.0,
        suggestion_id.0,
    )
    .fetch_optional(&mut *database)
    .await?;
    let Some(suggestion) = suggestion else {
        return Ok(None);
    };
    let title = &suggestion.title.0;
    let subject =
        find_or_insert_subject(&mut *database, user_id, title, &suggestion.summary.0).await?;
    if let (None, Some(category_id)) = (subject.category_id, suggestion.category_id) {
        assign_category(&mut *database, user_id, subject.id, category_id).await?;
    }
    connect_suggesting_subjects(database, user_id, &subject).await?;
    Ok(Some(subject))
}

pub async fn connect_suggesting_subjects(
    database: &mut PgConnection,
    user_id: UserId,
    subject: &Subject,
) -> sqlx::Result<()> {
    let suggestions = sqlx::query!(
        r#"
        DELETE FROM subject_suggestions
        WHERE user_id = $1 AND fingerprint = $2
        RETURNING
            from_subject_id AS "from_subject_id: SubjectId",
            kind AS "kind: SubjectConnectionKind"
        "#,
        user_id.0,
        fingerprint_title(subject.title.as_str())?,
    )
    .fetch_all(&mut *database)
    .await?;
    for suggestion in suggestions {
        let connection = SubjectConnection {
            from_subject_id: suggestion.from_subject_id,
            to_subject_id: subject.id,
            kind: suggestion.kind,
        };
        insert_subject_connection(database, user_id, &connection).await?;
    }
    Ok(())
}
