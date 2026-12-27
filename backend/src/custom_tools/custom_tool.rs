use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{accounts::user::UserId, privacy::private::Private};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct CustomToolId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "custom_tool_state", rename_all = "snake_case")]
pub enum CustomToolState {
    Requested,
    Built,
    Crashed,
    Repaired,
    Changing,
    Broken,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolInput {
    pub name: String,
    pub description: String,
}

#[derive(Serialize)]
pub struct FilledInput {
    name: String,
    value: String,
}

#[derive(Serialize)]
pub struct UsableTool {
    pub version: i32,
    pub name: String,
    pub code: String,
    pub inputs: Vec<FilledInput>,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ToolAvailability {
    WaitingForModel,
    Paused,
    Requested,
    Crashed,
    Changing,
    Broken,
    Usable(UsableTool),
}

#[derive(Clone, Copy)]
pub enum BuilderChoice {
    Chosen,
    Paused,
    Missing,
}

impl BuilderChoice {
    pub fn from_pause(is_paused: Option<bool>) -> Self {
        match is_paused {
            Some(true) => Self::Paused,
            Some(false) => Self::Chosen,
            None => Self::Missing,
        }
    }
}

impl ToolAvailability {
    pub fn describe(state: CustomToolState, builder: BuilderChoice, tool: UsableTool) -> Self {
        match (state, builder) {
            (CustomToolState::Built | CustomToolState::Repaired, _) => Self::Usable(tool),
            (CustomToolState::Broken, _) => Self::Broken,
            (CustomToolState::Changing, _) => Self::Changing,
            (_, BuilderChoice::Missing) => Self::WaitingForModel,
            (_, BuilderChoice::Paused) => Self::Paused,
            (CustomToolState::Requested, BuilderChoice::Chosen) => Self::Requested,
            (CustomToolState::Crashed, BuilderChoice::Chosen) => Self::Crashed,
        }
    }
}

pub fn fill_inputs(inputs: Vec<ToolInput>, values: Vec<String>) -> Vec<FilledInput> {
    let values = values.into_iter().chain(std::iter::repeat(String::new()));
    inputs
        .into_iter()
        .zip(values)
        .map(|(ToolInput { name, .. }, value)| FilledInput { name, value })
        .collect()
}

pub async fn request_tool(
    database: &mut PgConnection,
    user_id: UserId,
    purpose: &str,
    inputs: &[ToolInput],
) -> sqlx::Result<Option<CustomToolId>> {
    sqlx::query_scalar!(
        r#"
        INSERT INTO custom_tools (id, user_id, purpose, inputs, example_values)
        SELECT $1, user_id, $3, $4, $5
        FROM language_model_purposes
        WHERE user_id = $2 AND purpose = 'tool_building'
        RETURNING id AS "id: CustomToolId"
        "#,
        Uuid::now_v7(),
        user_id.0,
        Private(purpose) as _,
        Private(inputs) as _,
        Private([] as [&str; 0]) as _,
    )
    .fetch_optional(database)
    .await
}
