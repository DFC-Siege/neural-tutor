use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use url::Url;
use uuid::Uuid;

use super::{
    passage::{PassageId, insert_passages, split_into_passages},
    source_purpose::SourcePurpose,
};
use crate::{
    privacy::{fingerprint::fingerprint_address, private::Private},
    {accounts::user::UserId, knowledge_graph::subject::SubjectId},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct SourceId(pub Uuid);

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SourceOrigin {
    Wikipedia { url: Url },
    Webpage { url: Url },
    Text,
}

#[derive(Serialize)]
pub struct Source {
    pub id: SourceId,
    pub title: String,
    pub origin: Private<SourceOrigin>,
    pub purpose: SourcePurpose,
}

pub struct NewSource {
    pub title: String,
    pub origin: SourceOrigin,
    pub content: String,
}

fn fingerprint_origin(origin: &SourceOrigin) -> sqlx::Result<Option<Vec<u8>>> {
    match origin {
        SourceOrigin::Wikipedia { url } | SourceOrigin::Webpage { url } => {
            fingerprint_address(url.as_str()).map(Some)
        }
        SourceOrigin::Text => Ok(None),
    }
}

pub async fn find_sources_of_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<Source>> {
    sqlx::query_as!(
        Source,
        r#"
        SELECT
            sources.id AS "id: SourceId",
            sources.title AS "title: Private<String>",
            sources.origin AS "origin: Private<SourceOrigin>",
            subject_sources.purpose AS "purpose: SourcePurpose"
        FROM sources
        JOIN subject_sources ON subject_sources.source_id = sources.id
        WHERE subject_sources.user_id = $1 AND subject_sources.subject_id = $2
        ORDER BY sources.created_at
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn find_or_insert_source(
    database: &PgPool,
    user_id: UserId,
    source: &NewSource,
) -> sqlx::Result<SourceId> {
    let mut transaction = database.begin().await?;
    let inserted_id = sqlx::query_scalar!(
        r#"
        INSERT INTO sources (id, user_id, title, origin, fingerprint)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT DO NOTHING
        RETURNING id AS "id: SourceId"
        "#,
        Uuid::now_v7(),
        user_id.0,
        Private(&source.title) as _,
        Private(&source.origin) as _,
        fingerprint_origin(&source.origin)?,
    )
    .fetch_optional(&mut *transaction)
    .await?;

    let source_id = match inserted_id {
        Some(source_id) => {
            let passages = split_into_passages(&source.content);
            let passages = passages
                .iter()
                .map(|content| (PassageId(Uuid::now_v7()), content.as_str()));
            insert_passages(&mut transaction, source_id, passages).await?;
            source_id
        }
        None => find_source_id_by_origin(&mut transaction, user_id, &source.origin).await?,
    };
    transaction.commit().await?;
    Ok(source_id)
}

async fn find_source_id_by_origin(
    database: &mut PgConnection,
    user_id: UserId,
    origin: &SourceOrigin,
) -> sqlx::Result<SourceId> {
    sqlx::query_scalar!(
        r#"
        SELECT id AS "id: SourceId"
        FROM sources
        WHERE user_id = $1 AND fingerprint = $2
        "#,
        user_id.0,
        fingerprint_origin(origin)?,
    )
    .fetch_one(database)
    .await
}

pub async fn link_source_to_subject(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    source_id: SourceId,
    purpose: SourcePurpose,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO subject_sources (user_id, subject_id, source_id, purpose)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (subject_id, source_id) DO UPDATE SET purpose = excluded.purpose
        WHERE excluded.purpose = 'explanation'
        "#,
        user_id.0,
        subject_id.0,
        source_id.0,
        purpose as SourcePurpose,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn unlink_source_from_subject(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    source_id: SourceId,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM subject_sources WHERE user_id = $1 AND subject_id = $2 AND source_id = $3",
        user_id.0,
        subject_id.0,
        source_id.0,
    )
    .execute(&mut *database)
    .await?;
    forget_unlinked_sources(database, user_id, &[source_id.0]).await
}

pub async fn forget_unlinked_sources(
    database: &mut PgConnection,
    user_id: UserId,
    source_ids: &[Uuid],
) -> sqlx::Result<()> {
    let forgotten_ids = sqlx::query_scalar!(
        r#"
        UPDATE sources
        SET fingerprint = NULL
        WHERE user_id = $1
            AND id = ANY($2)
            AND NOT EXISTS (SELECT FROM subject_sources WHERE source_id = sources.id)
        RETURNING id
        "#,
        user_id.0,
        source_ids,
    )
    .fetch_all(&mut *database)
    .await?;
    sqlx::query!(
        r#"
        DELETE FROM source_passages
        WHERE source_id = ANY($1)
            AND NOT EXISTS (SELECT FROM citations WHERE passage_id = source_passages.id)
        "#,
        &forgotten_ids,
    )
    .execute(&mut *database)
    .await?;
    sqlx::query!(
        r#"
        DELETE FROM sources
        WHERE id = ANY($1)
            AND NOT EXISTS (SELECT FROM source_passages WHERE source_id = sources.id)
        "#,
        &forgotten_ids,
    )
    .execute(database)
    .await?;
    Ok(())
}
