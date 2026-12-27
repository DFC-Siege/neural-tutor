use sqlx::PgPool;

use super::SharedModelId;

pub enum DefaultChoice {
    Chosen,
    NotSuitable,
}

pub async fn find_default_model_id(database: &PgPool) -> sqlx::Result<Option<SharedModelId>> {
    sqlx::query_scalar!(r#"SELECT id AS "id: SharedModelId" FROM shared_models WHERE is_default"#)
        .fetch_optional(database)
        .await
}

pub async fn choose_default_model(
    database: &PgPool,
    id: SharedModelId,
) -> sqlx::Result<DefaultChoice> {
    let mut transaction = database.begin().await?;
    sqlx::query!(
        "UPDATE shared_models SET is_default = false WHERE is_default AND id <> $1",
        id.0
    )
    .execute(&mut *transaction)
    .await?;
    let result = sqlx::query!(
        "UPDATE shared_models SET is_default = true WHERE id = $1 AND 'lessons' = ANY (tasks)",
        id.0,
    )
    .execute(&mut *transaction)
    .await?;
    if result.rows_affected() == 0 {
        return Ok(DefaultChoice::NotSuitable);
    }
    transaction.commit().await?;
    Ok(DefaultChoice::Chosen)
}

pub async fn clear_default_model(database: &PgPool, id: SharedModelId) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE shared_models SET is_default = false WHERE id = $1",
        id.0
    )
    .execute(database)
    .await?;
    Ok(())
}
