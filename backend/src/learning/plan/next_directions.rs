use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    learning_plan::{LearningPlan, find_learning_plan},
    plan_draft::{describe_chapters, shorten},
};
use crate::{
    accounts::{language::find_writing_instructions, user::UserId},
    knowledge_graph::subject::{Subject, SubjectId, find_subject_by_id, find_subjects},
    language_models::{language_model::LanguageModel, providers::LanguageModelPrompt},
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

const DIRECTION_INSTRUCTIONS: &str = "\
A learner is finishing a learning plan and wonders what to learn next. Suggest three to five \
directions that build on what they learned and that help with what they want to be able to do. Make \
the directions clearly different from each other, and put the most useful one first. Do not suggest \
what the plan or the learner's other subjects already cover.

title: The direction in two to six words, understandable without the plan, such as 'Basic Japanese \
kanji' instead of 'Kanji'.

reason: One short sentence, addressed as you, on what the learner can do with it and how it builds \
on what they learned.

Write in the language of the learner's plan, never in the language they are learning.";

const MAXIMUM_DIRECTIONS: usize = 5;
const MAXIMUM_KNOWN_SUBJECTS: usize = 500;
const MAXIMUM_TITLE_CHARACTERS: usize = 200;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DirectionsDraft {
    directions: Vec<NextDirection>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NextDirection {
    title: String,
    reason: String,
}

pub async fn suggest_next_directions(
    state: &ApplicationState,
    user_id: UserId,
    subject_id: SubjectId,
) -> ApplicationResult<Vec<NextDirection>> {
    let database = &state.database;
    let subject = find_subject_by_id(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let plan = find_learning_plan(database, user_id, subject_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let subjects = find_subjects(database, user_id).await?;
    let writing_instructions = find_writing_instructions(database, user_id).await?;
    let prompt = build_directions_prompt(&subject, &plan, &subjects, &writing_instructions);
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let draft: DirectionsDraft = language_model.request_answer(prompt).await?;
    let directions: Vec<NextDirection> = draft
        .directions
        .into_iter()
        .map(|direction| NextDirection {
            title: shorten(&direction.title, MAXIMUM_TITLE_CHARACTERS),
            reason: direction.reason,
        })
        .filter(|direction| !direction.title.is_empty())
        .take(MAXIMUM_DIRECTIONS)
        .collect();
    if directions.is_empty() {
        return Err(ApplicationError::LanguageModelFailed(
            "The language model did not suggest anything".to_owned(),
        ));
    }
    Ok(directions)
}

fn build_directions_prompt(
    subject: &Subject,
    plan: &LearningPlan,
    subjects: &[Subject],
    writing_instructions: &str,
) -> LanguageModelPrompt {
    let known_titles: Vec<&str> = subjects
        .iter()
        .rev()
        .take(MAXIMUM_KNOWN_SUBJECTS)
        .map(|known| known.title.as_str())
        .collect();
    LanguageModelPrompt {
        instructions: format!("{DIRECTION_INSTRUCTIONS}{writing_instructions}"),
        message: format!(
            "The learner's subjects:\n{}\n\nSubject of the plan: {}\nChapters:\n{}\n\
             What the learner wants and already knows: {}",
            known_titles.join("\n"),
            subject.title.as_str(),
            describe_chapters(&plan.chapters.iter().collect::<Vec<_>>()),
            plan.wish,
        ),
        images: Vec::new(),
    }
}
