use super::{inquiry::Inquiry, plan::plan_position::PlanPosition, question::Question};
use crate::{
    knowledge_graph::subject::SubjectTitle, language_models::providers::LanguageModelPrompt,
    sources::passage::Passage,
};

pub struct LessonContext<'a> {
    pub instructions: String,
    pub subject_title: &'a SubjectTitle,
    pub question: &'a Question,
    pub previous_inquiries: &'a [Inquiry],
    pub plan: Option<PlanPosition<'a>>,
    pub known_subject_titles: &'a [String],
    pub known_category_paths: &'a [String],
    pub known_cards: &'a [String],
    pub passages: &'a [Passage],
}

pub fn build_lesson_prompt(context: LessonContext) -> LanguageModelPrompt {
    let previous_inquiries: String = context
        .previous_inquiries
        .iter()
        .map(|inquiry| {
            format!(
                "Question: {}\nAnswer: {}\n\n",
                inquiry.question, inquiry.explanation
            )
        })
        .collect();

    let passages: String = context
        .passages
        .iter()
        .zip(1..)
        .map(|(passage, number)| {
            format!(
                "[{number}] {}: {}\n\n",
                passage.source_title, passage.content
            )
        })
        .collect();

    let message = format!(
        "Known subjects:\n{}\n\nKnown categories:\n{}\n\nCards the learner already has, with their category:\n{}\n\n\
         Previous inquiries:\n{}\n\
         Source passages:\n{}\n\
         {}\
         Subject: {}\nQuestion: {}",
        context.known_subject_titles.join("\n"),
        context.known_category_paths.join("\n"),
        context.known_cards.join("\n"),
        previous_inquiries,
        passages,
        context
            .plan
            .as_ref()
            .map_or(String::new(), PlanPosition::describe),
        context.subject_title.as_str(),
        context.question.as_str(),
    );

    LanguageModelPrompt {
        instructions: context.instructions,
        message,
    }
}
