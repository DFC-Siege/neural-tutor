use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{lessons::saved_lesson::lock_knowledge_graph, stored_media::StoredMedia};
use crate::{
    accounts::user::UserId,
    knowledge_graph::subject::SubjectId,
    privacy::private::Private,
    server::application_error::{ApplicationError, ApplicationResult},
    sources::source::{SourceId, forget_unlinked_sources, unlink_source_from_subject},
};

pub async fn delete_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> ApplicationResult<()> {
    let mut transaction = database.begin().await?;
    lock_knowledge_graph(&mut transaction, user_id).await?;
    let source_ids = sqlx::query_scalar!(
        r#"
        SELECT source_id AS "source_id!"
        FROM subject_sources
        WHERE user_id = $1 AND subject_id = $2
        UNION
        SELECT source_passages.source_id
        FROM source_passages
        JOIN citations ON citations.passage_id = source_passages.id
        JOIN inquiries ON inquiries.id = citations.inquiry_id
        WHERE inquiries.user_id = $1 AND inquiries.subject_id = $2
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(&mut *transaction)
    .await?;
    let result = sqlx::query!(
        "DELETE FROM subjects WHERE user_id = $1 AND id = $2",
        user_id.0,
        subject_id.0,
    )
    .execute(&mut *transaction)
    .await?;
    if result.rows_affected() == 0 {
        return Err(ApplicationError::NotFound);
    }
    forget_unlinked_sources(&mut transaction, user_id, &source_ids).await?;
    transaction.commit().await?;
    Ok(())
}

pub async fn remove_source_from_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    source_id: SourceId,
) -> sqlx::Result<()> {
    let mut transaction = database.begin().await?;
    lock_knowledge_graph(&mut transaction, user_id).await?;
    let media_ids = find_media_of_file(&mut transaction, user_id, subject_id, source_id).await?;
    sqlx::query!("DELETE FROM media WHERE id = ANY($1)", &media_ids)
        .execute(&mut *transaction)
        .await?;
    unlink_source_from_subject(&mut transaction, user_id, subject_id, source_id).await?;
    transaction.commit().await
}

pub async fn find_media_of_file(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    file_id: SourceId,
) -> sqlx::Result<Vec<Uuid>> {
    let media = sqlx::query!(
        r#"
        SELECT media.id, media.content AS "content: Private<StoredMedia>"
        FROM media
        JOIN inquiries ON inquiries.id = media.inquiry_id
        WHERE media.user_id = $1 AND inquiries.subject_id = $2
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await?;
    Ok(media
        .into_iter()
        .filter(|item| {
            matches!(item.content.0, StoredMedia::QuestionFile { source_id } if source_id == file_id)
        })
        .map(|item| item.id)
        .collect())
}
