use std::collections::HashMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    accounts::user::UserId, knowledge_graph::subject::SubjectId, learning::inquiry::InquiryId,
    privacy::private::Private,
};

const MAXIMUM_TOOLS: usize = 2;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LessonToolDraft {
    pub name: String,
    pub inputs: Vec<String>,
    pub task: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum LessonToolKind {
    FunctionPlot,
    MatrixMultiplication,
    Formula,
    ChemicalEquation,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LessonTool {
    pub task: String,
    #[serde(flatten)]
    pub settings: ToolSettings,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToolSettings {
    FunctionPlot {
        expressions: Vec<String>,
    },
    MatrixMultiplication {
        first: String,
        second: String,
    },
    Formula {
        equation: String,
        known_values: Vec<String>,
    },
    ChemicalEquation {
        equation: String,
    },
}

impl LessonToolDraft {
    pub fn built_in_kind(&self) -> Option<LessonToolKind> {
        match self.name.as_str() {
            "function_plot" => Some(LessonToolKind::FunctionPlot),
            "matrix_multiplication" => Some(LessonToolKind::MatrixMultiplication),
            "formula" => Some(LessonToolKind::Formula),
            "chemical_equation" => Some(LessonToolKind::ChemicalEquation),
            _ => None,
        }
    }

    fn to_tool(&self) -> Option<LessonTool> {
        let settings = match (self.built_in_kind()?, self.inputs.as_slice()) {
            (LessonToolKind::FunctionPlot, expressions @ [_, ..]) => ToolSettings::FunctionPlot {
                expressions: expressions.to_vec(),
            },
            (LessonToolKind::MatrixMultiplication, [first, second]) => {
                ToolSettings::MatrixMultiplication {
                    first: first.clone(),
                    second: second.clone(),
                }
            }
            (LessonToolKind::Formula, [equation, known_values @ ..]) => ToolSettings::Formula {
                equation: equation.clone(),
                known_values: known_values.to_vec(),
            },
            (LessonToolKind::ChemicalEquation, [equation]) => ToolSettings::ChemicalEquation {
                equation: equation.clone(),
            },
            _ => return None,
        };
        Some(LessonTool {
            task: self.task.clone(),
            settings,
        })
    }
}

pub async fn insert_tools(
    database: &mut PgConnection,
    user_id: UserId,
    inquiry_id: InquiryId,
    drafts: &[LessonToolDraft],
) -> sqlx::Result<()> {
    let tools = drafts.iter().filter_map(LessonToolDraft::to_tool);
    for tool in tools.take(MAXIMUM_TOOLS) {
        sqlx::query!(
            "INSERT INTO lesson_tools (id, user_id, inquiry_id, tool) VALUES ($1, $2, $3, $4)",
            Uuid::now_v7(),
            user_id.0,
            inquiry_id.0,
            Private(tool) as _,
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
            lesson_tools.tool AS "tool: Private<LessonTool>"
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
