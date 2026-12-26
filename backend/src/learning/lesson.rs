use schemars::JsonSchema;
use serde::Deserialize;

use super::{citation::ProposedCitation, inquiry::InquiryDepth, lesson_tool::LessonToolDraft};
use crate::{
    knowledge_graph::connection::SubjectConnectionKind, practice::practice_card::NewPracticeCard,
};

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
    pub practice_cards: Vec<NewPracticeCard>,
    pub tools: Vec<LessonToolDraft>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RelatedSubject {
    pub title: String,
    pub summary: String,
    pub category_path: Vec<String>,
    pub connection_kind: SubjectConnectionKind,
}
