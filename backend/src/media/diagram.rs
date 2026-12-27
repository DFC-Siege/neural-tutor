use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    accounts::user::UserId,
    language_models::{language_model::LanguageModel, providers::LanguageModelPrompt},
    learning::inquiry::{InquiryId, find_inquiry},
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

const MAXIMUM_BOXES: usize = 12;

const DIAGRAM_INSTRUCTIONS: &str = "\
You turn an explanation into a simple diagram of boxes and arrows that makes its reasoning visible.

caption: One short sentence that says what the diagram shows.

boxes: Three to eight labels of at most five words each.

arrows: How the boxes lead to each other. from_box and to_box are positions in the list of boxes, \
starting at 0. The label is at most three words and may be empty. Every box has an arrow.

Write in the language of the explanation.";

#[derive(Debug, Serialize, Deserialize)]
pub struct Diagram {
    boxes: Vec<String>,
    arrows: Vec<DiagramArrow>,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DiagramArrow {
    from_box: usize,
    to_box: usize,
    label: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DiagramDraft {
    caption: String,
    boxes: Vec<String>,
    arrows: Vec<DiagramArrow>,
}

pub struct CaptionedDiagram {
    pub caption: String,
    pub diagram: Diagram,
}

pub async fn draw_diagram(
    state: &ApplicationState,
    user_id: UserId,
    inquiry_id: InquiryId,
) -> ApplicationResult<CaptionedDiagram> {
    let inquiry = find_inquiry(&state.database, user_id, inquiry_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    let prompt = LanguageModelPrompt {
        instructions: DIAGRAM_INSTRUCTIONS.to_owned(),
        message: format!("{}\n\n{}", inquiry.question, inquiry.explanation),
        images: Vec::new(),
    };
    let language_model = LanguageModel::of_user(state, user_id).await?;
    let draft: DiagramDraft = language_model.request_answer(prompt).await?;
    create_diagram(draft).ok_or(ApplicationError::LanguageModelFailed(
        "The language model did not draw a usable diagram".to_owned(),
    ))
}

fn create_diagram(draft: DiagramDraft) -> Option<CaptionedDiagram> {
    let mut boxes = draft.boxes;
    boxes.truncate(MAXIMUM_BOXES);
    let mut arrows = draft.arrows;
    arrows.retain(|arrow| {
        arrow.from_box < boxes.len() && arrow.to_box < boxes.len() && arrow.from_box != arrow.to_box
    });
    (!arrows.is_empty()).then_some(CaptionedDiagram {
        caption: draft.caption,
        diagram: Diagram { boxes, arrows },
    })
}
