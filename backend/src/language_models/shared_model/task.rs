use serde::{Deserialize, Serialize};

use crate::language_models::model_purpose::ModelPurpose;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "model_task", rename_all = "snake_case")]
pub enum ModelTask {
    Lessons,
    WebSearch,
    LessonReview,
    ToolBuilding,
}

impl From<ModelPurpose> for ModelTask {
    fn from(purpose: ModelPurpose) -> Self {
        match purpose {
            ModelPurpose::WebSearch => Self::WebSearch,
            ModelPurpose::LessonReview => Self::LessonReview,
            ModelPurpose::ToolBuilding => Self::ToolBuilding,
        }
    }
}
