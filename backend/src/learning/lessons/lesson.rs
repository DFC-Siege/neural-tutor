use schemars::JsonSchema;
use serde::Deserialize;

use super::{
    citation::ProposedCitation,
    custom_tool_use::{NewToolDraft, ReusedToolDraft},
    lesson_tool::{LessonToolDraft, LessonToolKind},
};
use crate::{
    exercises::exercise_draft::ExerciseDrafts,
    knowledge_graph::{classification::Classification, connection::SubjectConnectionKind},
    learning::inquiry::InquiryDepth,
    practice::practice_card::NewPracticeCard,
};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub subject_title: String,
    pub explanation: String,
    pub citations: Vec<ProposedCitation>,
    pub depth: InquiryDepth,
    pub subject_summary: String,
    pub classification: Classification,
    pub related_subjects: Vec<RelatedSubject>,
    pub practice_cards: Vec<NewPracticeCard>,
    pub exercises: ExerciseDrafts,
    pub tools: Vec<LessonToolDraft>,
    pub tools_useful_for_subject: Vec<LessonToolKind>,
    pub reused_custom_tools: Vec<ReusedToolDraft>,
    pub new_custom_tools: Vec<NewToolDraft>,
    pub video_would_help: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RelatedSubject {
    pub title: String,
    pub summary: String,
    pub classification: Classification,
    pub connection_kind: SubjectConnectionKind,
    pub taught_at_places: Vec<usize>,
}
