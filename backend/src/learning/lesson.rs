use schemars::JsonSchema;
use serde::Deserialize;

use super::inquiry::InquiryDepth;
use crate::knowledge_graph::connection::SubjectConnectionKind;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub explanation: String,
    pub depth: InquiryDepth,
    pub subject_summary: String,
    pub category_path: Vec<String>,
    pub related_subjects: Vec<RelatedSubject>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RelatedSubject {
    pub title: String,
    pub summary: String,
    pub connection_kind: SubjectConnectionKind,
}
