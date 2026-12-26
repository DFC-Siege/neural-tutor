use schemars::JsonSchema;
use serde::Deserialize;

use super::{citation::ProposedCitation, inquiry::InquiryDepth};
use crate::{knowledge_graph::connection::SubjectConnectionKind, vocabulary::word::NewWord};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LessonKind {
    Explanation,
    HumanLanguage,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub subject_title: String,
    pub explanation: String,
    pub citations: Vec<ProposedCitation>,
    pub depth: InquiryDepth,
    pub subject_summary: String,
    pub category_path: Vec<String>,
    pub related_subjects: Vec<RelatedSubject>,
    pub vocabulary: Vec<NewWord>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RelatedSubject {
    pub title: String,
    pub summary: String,
    pub category_path: Vec<String>,
    pub connection_kind: SubjectConnectionKind,
}
