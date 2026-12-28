use sqlx::PgPool;

use super::subject_suggestion::SubjectSuggestionId;
use crate::{
    accounts::user::UserId, knowledge_graph::subject::SubjectId, privacy::private::Private,
};

#[derive(Clone, Copy)]
pub enum UnplacedConceptId {
    Suggestion(SubjectSuggestionId),
    Subject(SubjectId),
}

pub struct UnplacedConcept {
    pub id: UnplacedConceptId,
    pub title: String,
    pub summary: String,
}

pub async fn find_unplaced_concepts(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Vec<UnplacedConcept>> {
    let suggestions = sqlx::query!(
        r#"
        SELECT DISTINCT ON (fingerprint)
            id AS "id: SubjectSuggestionId",
            title AS "title: Private<String>",
            summary AS "summary: Private<String>"
        FROM subject_suggestions
        WHERE user_id = $1
        ORDER BY fingerprint, created_at
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await?
    .into_iter()
    .map(|row| UnplacedConcept {
        id: UnplacedConceptId::Suggestion(row.id),
        title: row.title.0,
        summary: row.summary.0,
    });
    let subjects = sqlx::query!(
        r#"
        SELECT
            id AS "id: SubjectId",
            title AS "title: Private<String>",
            summary AS "summary: Private<String>"
        FROM subjects
        WHERE user_id = $1
            AND NOT EXISTS (SELECT FROM inquiries WHERE subject_id = subjects.id)
            AND NOT EXISTS (SELECT FROM learning_plans WHERE subject_id = subjects.id)
            AND NOT EXISTS (SELECT FROM teaching_places WHERE subject_id = subjects.id)
        ORDER BY created_at
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await?
    .into_iter()
    .map(|row| UnplacedConcept {
        id: UnplacedConceptId::Subject(row.id),
        title: row.title.0,
        summary: row.summary.0,
    });
    Ok(suggestions.chain(subjects).collect())
}
