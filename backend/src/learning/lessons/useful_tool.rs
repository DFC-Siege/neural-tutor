use sqlx::{PgConnection, PgPool};

use super::{
    lesson::Lesson,
    lesson_tool::{LessonToolDraft, LessonToolKind},
};
use crate::{accounts::user::UserId, knowledge_graph::subject::SubjectId};

pub async fn insert_useful_tools(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    lesson: &Lesson,
) -> sqlx::Result<()> {
    let kinds_in_lesson = lesson
        .tools
        .iter()
        .filter_map(LessonToolDraft::built_in_kind);
    for kind in kinds_in_lesson.chain(lesson.tools_useful_for_subject.iter().copied()) {
        sqlx::query!(
            r#"
            INSERT INTO subject_tools (user_id, subject_id, tool_kind)
            VALUES ($1, $2, $3)
            ON CONFLICT DO NOTHING
            "#,
            user_id.0,
            subject_id.0,
            kind as LessonToolKind,
        )
        .execute(&mut *database)
        .await?;
    }
    Ok(())
}

pub async fn find_useful_tools(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<LessonToolKind>> {
    sqlx::query_scalar!(
        r#"
        SELECT tool_kind AS "tool_kind: LessonToolKind"
        FROM subject_tools
        WHERE user_id = $1 AND subject_id = $2
        ORDER BY tool_kind
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await
}
