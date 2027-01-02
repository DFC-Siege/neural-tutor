use super::{chapter::Chapter, learning_plan::LearningPlan};
use crate::knowledge_graph::subject::SubjectId;

pub enum PlanBasis {
    New,
    ContinuationOf(SubjectId),
    Revision(LearningPlan),
    Extension(LearningPlan),
}

impl PlanBasis {
    pub fn kept_chapters(&self) -> Vec<&Chapter> {
        match self {
            Self::New | Self::ContinuationOf(_) => Vec::new(),
            Self::Revision(plan) => plan
                .chapters
                .iter()
                .filter(|chapter| chapter.is_opened())
                .collect(),
            Self::Extension(plan) => plan.chapters.iter().collect(),
        }
    }

    pub fn replaced_chapters(&self) -> Vec<&Chapter> {
        match self {
            Self::New | Self::ContinuationOf(_) | Self::Extension(_) => Vec::new(),
            Self::Revision(plan) => plan
                .chapters
                .iter()
                .filter(|chapter| !chapter.is_opened())
                .collect(),
        }
    }

    pub fn describe_task(&self) -> &'static str {
        match self {
            Self::New | Self::Revision(_) => "",
            Self::ContinuationOf(_) => {
                "The learner continues from an earlier plan. Build on what they learned there, and \
                 do not teach it again.\n"
            }
            Self::Extension(_) => {
                "The learner adds to this plan. The new chapters teach only the learner's request, \
                 also when it goes beyond the subject. The approach still describes the whole plan.\n"
            }
        }
    }
}
