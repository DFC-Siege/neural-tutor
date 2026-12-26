use std::collections::HashMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool, types::Json};
use uuid::Uuid;

use super::inquiry::InquiryId;
use crate::{accounts::user::UserId, knowledge_graph::subject::SubjectId};

const MAXIMUM_TOOLS: usize = 2;

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LessonTool {
    pub kind: LessonToolKind,
    pub inputs: Vec<String>,
    pub task: String,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LessonToolKind {
    FunctionPlot,
    MatrixMultiplication,
    Formula,
    ChemicalEquation,
}

pub async fn insert_tools(
    database: &mut PgConnection,
    user_id: UserId,
    inquiry_id: InquiryId,
    tools: &[LessonTool],
) -> sqlx::Result<()> {
    let usable_tools = tools.iter().filter(|tool| !tool.inputs.is_empty());
    for tool in usable_tools.take(MAXIMUM_TOOLS) {
        sqlx::query!(
            "INSERT INTO lesson_tools (id, user_id, inquiry_id, tool) VALUES ($1, $2, $3, $4)",
            Uuid::now_v7(),
            user_id.0,
            inquiry_id.0,
            Json(tool) as _,
        )
        .execute(&mut *database)
        .await?;
    }
    Ok(())
}

pub async fn find_tools_of_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<HashMap<InquiryId, Vec<LessonTool>>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            lesson_tools.inquiry_id AS "inquiry_id: InquiryId",
            lesson_tools.tool AS "tool: Json<LessonTool>"
        FROM lesson_tools
        JOIN inquiries ON inquiries.id = lesson_tools.inquiry_id
        WHERE inquiries.user_id = $1 AND inquiries.subject_id = $2
        ORDER BY lesson_tools.id
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await?;
    let mut tools: HashMap<InquiryId, Vec<LessonTool>> = HashMap::new();
    for row in rows {
        tools.entry(row.inquiry_id).or_default().push(row.tool.0);
    }
    Ok(tools)
}
