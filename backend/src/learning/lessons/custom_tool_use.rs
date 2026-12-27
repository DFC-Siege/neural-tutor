use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

use super::lesson::Lesson;
use crate::{
    accounts::user::UserId,
    custom_tools::{
        catalog::{CatalogSource, find_catalog},
        crash::CustomToolUseId,
        custom_tool::{
            BuilderChoice, CustomToolId, CustomToolState, ToolAvailability, ToolInput, UsableTool,
            fill_inputs, request_tool,
        },
        shared_tool::copy_shared_tool,
    },
    knowledge_graph::subject::SubjectId,
    learning::inquiry::InquiryId,
    privacy::private::Private,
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
    tool_id: CustomToolId,
    can_be_restored: bool,
    subject_title: String,
    question: String,
    task: String,
    progress: Option<Value>,
    #[serde(with = "time::serde::rfc3339::option")]
    progress_saved_at: Option<OffsetDateTime>,
    tool: ToolAvailability,
}

#[derive(Clone, Copy)]
pub enum ToolUseSelection {
    OfSubject(SubjectId),
    OfTool(CustomToolId),
}

pub async fn insert_custom_tools(
    database: &mut PgConnection,
    user_id: UserId,
    inquiry_id: InquiryId,
    lesson: &Lesson,
) -> sqlx::Result<()> {
    let catalog = find_catalog(&mut *database, user_id).await?;
    let reused_tools = lesson.reused_custom_tools.iter().filter_map(|draft| {
        let tool = catalog.iter().find(|tool| {
            tool.name == draft.tool_name && tool.inputs.len() == draft.input_values.len()
        })?;
        Some((tool.source, draft))
    });
    for (source, draft) in reused_tools.take(MAXIMUM_REUSED_TOOLS) {
        let own_tool_id = match source {
            CatalogSource::Own(tool_id) => Some(tool_id),
            CatalogSource::Shared(shared_tool_id) => {
                copy_shared_tool(database, user_id, shared_tool_id).await?
            }
        };
        if let Some(tool_id) = own_tool_id {
            let tool_use = NewToolUse {
                tool_id,
                task: &draft.task,
                input_values: draft.input_values.iter().map(String::as_str).collect(),
            };
            insert_use(database, user_id, inquiry_id, tool_use).await?;
        }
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
        Private(tool_use.task) as _,
        Private(tool_use.input_values) as _,
    )
    .execute(database)
    .await?;
    Ok(())
}

pub async fn find_custom_tool_uses(
    database: &PgPool,
    user_id: UserId,
    selection: ToolUseSelection,
) -> sqlx::Result<Vec<CustomToolUse>> {
    let (subject_id, tool_id) = match selection {
        ToolUseSelection::OfSubject(subject_id) => (Some(subject_id.0), None),
        ToolUseSelection::OfTool(tool_id) => (None, Some(tool_id.0)),
    };
    let rows = sqlx::query!(
        r#"
        SELECT
            custom_tool_uses.id AS "id: CustomToolUseId",
            custom_tool_uses.inquiry_id AS "inquiry_id: InquiryId",
            custom_tool_uses.tool_id AS "tool_id: CustomToolId",
            custom_tool_uses.has_failed,
            custom_tools.version,
            custom_tools.previous_content IS NOT NULL AS "can_be_restored!",
            EXISTS (
                SELECT FROM language_model_purposes
                WHERE
                    language_model_purposes.user_id = custom_tools.user_id
                    AND language_model_purposes.purpose = 'tool_building'
            ) AS "has_builder!",
            subjects.title AS "subject_title: Private<String>",
            inquiries.question AS "question: Private<String>",
            custom_tool_uses.task AS "task: Private<String>",
            custom_tool_uses.progress AS "progress: Private<Value>",
            custom_tool_uses.progress_saved_at,
            custom_tool_uses.input_values AS "input_values: Private<Vec<String>>",
            custom_tools.state AS "state: CustomToolState",
            custom_tools.inputs AS "inputs: Private<Vec<ToolInput>>",
            custom_tools.name AS "name: Private<String>",
            custom_tools.code AS "code: Private<String>"
        FROM custom_tool_uses
        JOIN custom_tools ON custom_tools.id = custom_tool_uses.tool_id
        JOIN inquiries ON inquiries.id = custom_tool_uses.inquiry_id
        JOIN subjects ON subjects.id = inquiries.subject_id
        WHERE
            inquiries.user_id = $1
            AND ($2::uuid IS NULL OR inquiries.subject_id = $2)
            AND ($3::uuid IS NULL OR custom_tool_uses.tool_id = $3)
        ORDER BY custom_tool_uses.id
        "#,
        user_id.0,
        subject_id,
        tool_id,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let builder = match row.has_builder {
                true => BuilderChoice::Chosen,
                false => BuilderChoice::Missing,
            };
            let usable_tool = UsableTool {
                version: row.version,
                name: row.name.map(String::from).unwrap_or_default(),
                code: row.code.map(String::from).unwrap_or_default(),
                inputs: fill_inputs(row.inputs.0, row.input_values.0),
            };
            CustomToolUse {
                id: row.id,
                inquiry_id: row.inquiry_id,
                tool_id: row.tool_id,
                can_be_restored: row.can_be_restored,
                subject_title: row.subject_title.0,
                question: row.question.0,
                task: row.task.0,
                progress: row.progress.map(Value::from),
                progress_saved_at: row.progress_saved_at,
                tool: match row.has_failed {
                    true => ToolAvailability::Broken,
                    false => ToolAvailability::describe(row.state, builder, usable_tool),
                },
            }
        })
        .collect())
}
