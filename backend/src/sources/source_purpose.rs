use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "source_purpose", rename_all = "snake_case")]
pub enum SourcePurpose {
    Explanation,
    PracticeTest,
    Curriculum,
}
