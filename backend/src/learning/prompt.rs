use super::{
    inquiry::{Inquiry, Question},
    lesson::LessonKind,
};
use crate::{
    knowledge_graph::subject::SubjectTitle, language_models::providers::LanguageModelPrompt,
    sources::passage::Passage,
};

const HUMAN_LANGUAGE_REMINDER: &str = "\n\n\
This is a practical language lesson. Teach the words and phrases themselves: write them in the \
language being learned with a translation, explain when to use each one, and end with one small \
exercise. Fill vocabulary with three to eight of those words or phrases.

Always write the language in its own script, such as 水 or みず and never only 'mizu'. Put the \
reading in pronunciation: for Japanese the kana and Latin letters, like 'みず (mizu)'. When the \
learner wants to learn to read, teach a few characters at a time: what each one looks like, how it \
sounds, and a word that uses it. Put those characters and words in vocabulary.";

pub struct LessonContext<'a> {
    pub instructions: String,
    pub subject_title: &'a SubjectTitle,
    pub question: &'a Question,
    pub previous_inquiries: &'a [Inquiry],
    pub known_subject_titles: &'a [String],
    pub known_category_paths: &'a [String],
    pub passages: &'a [Passage],
    pub lesson_kind: LessonKind,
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

    let reminder = match context.lesson_kind {
        LessonKind::Explanation => "",
        LessonKind::HumanLanguage => HUMAN_LANGUAGE_REMINDER,
    };

    let message = format!(
        "Known subjects:\n{}\n\nKnown categories:\n{}\n\nPrevious inquiries:\n{}\n\
         Source passages:\n{}\n\
         Subject: {}\nQuestion: {}{reminder}",
        context.known_subject_titles.join("\n"),
        context.known_category_paths.join("\n"),
        previous_inquiries,
        passages,
        context.subject_title.as_str(),
        context.question.as_str(),
    );

    LanguageModelPrompt {
        instructions: context.instructions,
        message,
    }
}
