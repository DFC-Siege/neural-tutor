use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolContent {
    pub name: String,
    pub description: String,
    pub code: String,
    pub example_values: Vec<String>,
}
