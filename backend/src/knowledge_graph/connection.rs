use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};

use super::subject::SubjectId;
use crate::accounts::user::UserId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "subject_connection_kind", rename_all = "snake_case")]
pub enum SubjectConnectionKind {
    Prerequisite,
    ExplainedBy,
    PartOf,
    RelatedTo,
}

#[derive(Serialize)]
pub struct SubjectConnection {
    pub from_subject_id: SubjectId,
    pub to_subject_id: SubjectId,
    pub kind: SubjectConnectionKind,
}

pub async fn find_subject_connections(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<Vec<SubjectConnection>> {
    sqlx::query_as!(
        SubjectConnection,
        r#"
        SELECT
            from_subject_id AS "from_subject_id: SubjectId",
            to_subject_id AS "to_subject_id: SubjectId",
            kind AS "kind: SubjectConnectionKind"
        FROM subject_connections
        WHERE user_id = $1
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await
}

pub async fn insert_subject_connection(
    database: &mut PgConnection,
    user_id: UserId,
    connection: &SubjectConnection,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO subject_connections (user_id, from_subject_id, to_subject_id, kind)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT DO NOTHING
        "#,
        user_id.0,
        connection.from_subject_id.0,
        connection.to_subject_id.0,
        connection.kind as SubjectConnectionKind,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn are_connected(
    database: &mut PgConnection,
    user_id: UserId,
    first_subject_id: SubjectId,
    second_subject_id: SubjectId,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"
        SELECT EXISTS (
            SELECT FROM subject_connections
            WHERE user_id = $1
                AND (from_subject_id, to_subject_id) IN (($2, $3), ($3, $2))
        ) AS "are_connected!"
        "#,
        user_id.0,
        first_subject_id.0,
        second_subject_id.0,
    )
    .fetch_one(database)
    .await
}
