use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use super::{
    category::{CategoryId, find_or_insert_category_path},
    subject::SubjectId,
};
use crate::accounts::user::UserId;

const MAXIMUM_CATEGORIES: usize = 3;

pub const CLASSIFICATION_INSTRUCTIONS: &str = "\
classification: Where a subject belongs. category_paths holds one to three categories, the most \
fitting first. Each path goes from broad to specific in two to four levels, and each item is one \
name such as Biology, never a path such as Science > Biology. Look for every category in which a \
learner would expect the subject, also in another field: Hiragana belongs to both the reading and \
the writing of Japanese, and the Fourier transform to both mathematics and signal processing. Give \
one path only when no other fits. Reuse known categories when they fit, add new ones when they are \
missing, and never use the subject itself as a category. \
scope is broad for a whole field such as Quantum mechanics, narrow for one specific idea, fact or \
technique such as the Pauli exclusion principle, and medium for what lies between.";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "subject_scope", rename_all = "snake_case")]
pub enum SubjectScope {
    Broad,
    Medium,
    Narrow,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Classification {
    pub category_paths: Vec<Vec<String>>,
    pub scope: SubjectScope,
}

pub async fn find_or_insert_categories(
    database: &mut PgConnection,
    user_id: UserId,
    classification: &Classification,
) -> sqlx::Result<Vec<CategoryId>> {
    let mut category_ids = Vec::new();
    for category_path in &classification.category_paths {
        if category_ids.len() == MAXIMUM_CATEGORIES {
            break;
        }
        let category_id =
            find_or_insert_category_path(&mut *database, user_id, category_path).await?;
        if let Some(category_id) = category_id
            && !category_ids.contains(&category_id)
        {
            category_ids.push(category_id);
        }
    }
    Ok(category_ids)
}

pub async fn classify_subject(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    classification: &Classification,
) -> sqlx::Result<()> {
    let category_ids = find_or_insert_categories(&mut *database, user_id, classification).await?;
    sqlx::query!(
        "UPDATE subjects SET scope = $3 WHERE user_id = $1 AND id = $2",
        user_id.0,
        subject_id.0,
        classification.scope as SubjectScope,
    )
    .execute(&mut *database)
    .await?;
    if category_ids.is_empty() {
        return Ok(());
    }
    sqlx::query!(
        "DELETE FROM subject_categories WHERE user_id = $1 AND subject_id = $2",
        user_id.0,
        subject_id.0,
    )
    .execute(&mut *database)
    .await?;
    sqlx::query!(
        r#"
        INSERT INTO subject_categories (user_id, subject_id, category_id, position)
        SELECT $1, $2, category_id, position
        FROM unnest($3::uuid[]) WITH ORDINALITY AS chosen (category_id, position)
        "#,
        user_id.0,
        subject_id.0,
        &category_ids as &[CategoryId],
    )
    .execute(database)
    .await?;
    Ok(())
}
