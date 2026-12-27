use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool, types::Json};
use uuid::Uuid;

use super::lesson::Lesson;
use crate::{
    accounts::user::UserId,
    custom_tools::custom_tool::{
        CustomToolId, CustomToolState, CustomToolUseId, ToolInput, UsableRevision, find_catalog,
        request_tool,
    },
    knowledge_graph::subject::SubjectId,
    learning::inquiry::InquiryId,
};

const MAXIMUM_REUSED_TOOLS: usize = 2;
const MAXIMUM_NEW_TOOLS: usize = 1;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReusedToolDraft {
    pub tool_name: String,
    pub input_values: Vec<String>,
    pub task: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewToolDraft {
    pub purpose: String,
    pub inputs: Vec<NewToolInput>,
    pub task: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewToolInput {
    pub name: String,
    pub description: String,
    pub value: String,
}

struct NewToolUse<'a> {
    tool_id: CustomToolId,
    task: &'a str,
    input_values: Vec<&'a str>,
}

#[derive(Serialize)]
pub struct CustomToolUse {
    id: CustomToolUseId,
    inquiry_id: InquiryId,
    task: String,
    tool: ToolAvailability,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum ToolAvailability {
    WaitingForModel,
    Requested,
    Usable {
        revision: UsableRevision,
        name: String,
        code: String,
        inputs: Vec<FilledInput>,
    },
    Crashed,
    Broken,
}

#[derive(Serialize)]
struct FilledInput {
    name: String,
    value: String,
}

pub async fn insert_custom_tools(
    database: &mut PgConnection,
    user_id: UserId,
    inquiry_id: InquiryId,
    lesson: &Lesson,
) -> sqlx::Result<()> {
    let catalog = find_catalog(&mut *database, user_id).await?;
    let reused_tools = lesson
        .reused_custom_tools
        .iter()
        .filter_map(|draft| {
            let tool = catalog.iter().find(|tool| {
                tool.name == draft.tool_name && tool.inputs.len() == draft.input_values.len()
            })?;
            Some(NewToolUse {
                tool_id: tool.id,
                task: &draft.task,
                input_values: draft.input_values.iter().map(String::as_str).collect(),
            })
        })
        .take(MAXIMUM_REUSED_TOOLS);
    for tool_use in reused_tools {
        insert_use(database, user_id, inquiry_id, tool_use).await?;
    }
    for draft in lesson.new_custom_tools.iter().take(MAXIMUM_NEW_TOOLS) {
        let inputs: Vec<_> = draft
            .inputs
            .iter()
            .map(|input| ToolInput {
                name: input.name.clone(),
                description: input.description.clone(),
            })
            .collect();
        if let Some(tool_id) = request_tool(database, user_id, &draft.purpose, &inputs).await? {
            let tool_use = NewToolUse {
                tool_id,
                task: &draft.task,
                input_values: draft
                    .inputs
                    .iter()
                    .map(|input| input.value.as_str())
                    .collect(),
            };
            insert_use(database, user_id, inquiry_id, tool_use).await?;
        }
    }
    Ok(())
}

async fn insert_use(
    database: &mut PgConnection,
    user_id: UserId,
    inquiry_id: InquiryId,
    tool_use: NewToolUse<'_>,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO custom_tool_uses (id, user_id, inquiry_id, tool_id, task, input_values)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
        Uuid::now_v7(),
        user_id.0,
        inquiry_id.0,
        tool_use.tool_id.0,
        tool_use.task,
        Json(tool_use.input_values) as _,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn find_custom_tools_of_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<Vec<CustomToolUse>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            custom_tool_uses.id AS "id: CustomToolUseId",
            custom_tool_uses.inquiry_id AS "inquiry_id: InquiryId",
            custom_tool_uses.has_failed,
            EXISTS (
                SELECT FROM language_model_purposes
                WHERE
                    language_model_purposes.user_id = custom_tools.user_id
                    AND language_model_purposes.purpose = 'tool_building'
            ) AS "has_builder!",
            custom_tool_uses.task,
            custom_tool_uses.input_values AS "input_values: Json<Vec<String>>",
            custom_tools.state AS "state: CustomToolState",
            custom_tools.inputs AS "inputs: Json<Vec<ToolInput>>",
            coalesce(custom_tools.name, '') AS "name!",
            coalesce(custom_tools.code, '') AS "code!"
        FROM custom_tool_uses
        JOIN custom_tools ON custom_tools.id = custom_tool_uses.tool_id
        JOIN inquiries ON inquiries.id = custom_tool_uses.inquiry_id
        WHERE inquiries.user_id = $1 AND inquiries.subject_id = $2
        ORDER BY custom_tool_uses.id
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let usable = |revision| ToolAvailability::Usable {
                revision,
                name: row.name,
                code: row.code,
                inputs: fill_inputs(row.inputs.0, row.input_values.0),
            };
            CustomToolUse {
                id: row.id,
                inquiry_id: row.inquiry_id,
                task: row.task,
                tool: match row.state {
                    _ if row.has_failed => ToolAvailability::Broken,
                    CustomToolState::Requested | CustomToolState::Crashed if !row.has_builder => {
                        ToolAvailability::WaitingForModel
                    }
                    CustomToolState::Requested => ToolAvailability::Requested,
                    CustomToolState::Built => usable(UsableRevision::Built),
                    CustomToolState::Crashed => ToolAvailability::Crashed,
                    CustomToolState::Repaired => usable(UsableRevision::Repaired),
                    CustomToolState::Broken => ToolAvailability::Broken,
                },
            }
        })
        .collect())
}

fn fill_inputs(inputs: Vec<ToolInput>, values: Vec<String>) -> Vec<FilledInput> {
    inputs
        .into_iter()
        .zip(values)
        .map(|(ToolInput { name, .. }, value)| FilledInput { name, value })
        .collect()
}
