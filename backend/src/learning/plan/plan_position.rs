use super::{
    chapter::{Chapter, ChapterState},
    learning_plan::LearningPlan,
};

const CHAPTER_LESSON_INSTRUCTIONS: &str = "\
Teach the current chapter now. This is its main lesson, so the explanation may take up to 700 words, \
in short sections with headings. Open with a question or situation that this chapter makes sense of. \
Build the idea step by step on what the learner already understands, show with a concrete example why \
it has to be so, and clear up a common misunderstanding. End with one question or small exercise in \
which the learner uses the idea, without giving its answer. Reach the goal of this chapter and leave \
the other chapters for later.";

const QUESTION_INSTRUCTIONS: &str = "\
The learner asks this while studying the current chapter. Answer it within that chapter, and say so \
when a later chapter explains it further.";

pub enum PlanPosition<'a> {
    ChapterLesson {
        plan: &'a LearningPlan,
        chapter: &'a Chapter,
        subject_summary: &'a str,
        earlier_questions: &'a [String],
    },
    QuestionInChapter {
        plan: &'a LearningPlan,
        chapter: &'a Chapter,
    },
}

impl PlanPosition<'_> {
    pub fn describe(&self) -> String {
        match self {
            Self::ChapterLesson {
                plan,
                chapter,
                subject_summary,
                earlier_questions,
            } => format!(
                "{}What the learner has seen so far: {subject_summary}\n\
                 Questions the learner asked earlier:\n{}\n\n{CHAPTER_LESSON_INSTRUCTIONS}\n\n",
                describe_plan(plan, chapter),
                earlier_questions.join("\n"),
            ),
            Self::QuestionInChapter { plan, chapter } => format!(
                "{}{QUESTION_INSTRUCTIONS}\n\n",
                describe_plan(plan, chapter)
            ),
        }
    }
}

fn describe_plan(plan: &LearningPlan, current_chapter: &Chapter) -> String {
    let chapters: String = plan
        .chapters
        .iter()
        .map(|chapter| format!("- {}{}\n", chapter.title, describe_progress(chapter)))
        .collect();
    format!(
        "Learning plan:\n{chapters}\n\
         What the learner wants and already knows: {}\n\
         Current chapter: {}\nGoal of this chapter: {}\n\n",
        plan.wish, current_chapter.title, current_chapter.goal,
    )
}

pub fn describe_progress(chapter: &Chapter) -> &'static str {
    match (chapter.state, chapter.has_lesson) {
        (ChapterState::Understood, _) => " (understood)",
        (ChapterState::Open, true) => " (opened)",
        (ChapterState::Open, false) => " (not opened yet)",
    }
}
