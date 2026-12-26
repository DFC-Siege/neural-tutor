use sqlx::PgPool;

use crate::{accounts::user::UserId, knowledge_graph::subject::SubjectId};

pub async fn find_favorites(database: &PgPool, user_id: UserId) -> sqlx::Result<Vec<SubjectId>> {
    sqlx::query_scalar!(
        r#"
        SELECT subject_id AS "subject_id: SubjectId"
        FROM favorites
        WHERE user_id = $1
        ORDER BY created_at
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn insert_favorite(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO favorites (subject_id, user_id)
        SELECT id, user_id FROM subjects WHERE user_id = $1 AND id = $2
        ON CONFLICT DO NOTHING
        "#,
        user_id.0,
        subject_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn delete_favorite(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM favorites WHERE user_id = $1 AND subject_id = $2",
        user_id.0,
        subject_id.0,
    )
    .execute(database)
    .await?;
    Ok(())
}
