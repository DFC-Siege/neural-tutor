use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::{
    exercises::exercise::Exercise,
    learning::{
        inquiry::InquiryId,
        lessons::{
            lesson_card::find_cards_of_lesson,
            lesson_exercise::{LessonExerciseId, find_exercises_of_lesson, replace_exercise},
        },
    },
    practice::{
        card_text::{CardText, replace_card_text},
        practice_card::PracticeCardId,
    },
};

const PARAGRAPH_SEPARATOR: &str = "\n\n";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LessonMaterial {
    Card(PracticeCardId, CardText),
    Exercise(LessonExerciseId, Exercise),
}

#[derive(Debug, Clone, PartialEq)]
pub enum LessonPart {
    Paragraph(String),
    Material(LessonMaterial),
}

pub struct PartText {
    pub label: &'static str,
    pub text: String,
}

impl LessonMaterial {
    pub fn is_same_item(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Card(id, _), Self::Card(other_id, _)) => id == other_id,
            (Self::Exercise(id, _), Self::Exercise(other_id, _)) => id == other_id,
            _ => false,
        }
    }

    pub async fn save(&self, database: &mut PgConnection) -> sqlx::Result<bool> {
        match self {
            Self::Card(id, card) => replace_card_text(database, *id, card).await,
            Self::Exercise(id, exercise) => replace_exercise(database, *id, exercise).await,
        }
    }
}

impl LessonPart {
    pub fn title(&self) -> &'static str {
        match self {
            Self::Paragraph(_) => "Paragraph of the explanation",
            Self::Material(LessonMaterial::Card(..)) => "Card",
            Self::Material(LessonMaterial::Exercise(..)) => "Exercise",
        }
    }

    pub fn texts(&self) -> Vec<PartText> {
        let mut texts = Vec::new();
        self.clone().map_texts(|label, text| {
            texts.push(PartText {
                label,
                text: text.clone(),
            });
            text
        });
        texts
    }

    pub fn replace_texts(&self, corrected_texts: Vec<String>) -> Option<Self> {
        let mut corrected_texts = corrected_texts.into_iter();
        let corrected = self
            .clone()
            .map_texts(|_, text| corrected_texts.next().unwrap_or(text))?;
        let keeps_every_text = corrected.texts().len() == self.texts().len()
            && corrected.count_distinct_texts() >= self.count_distinct_texts();
        (keeps_every_text || matches!(self, Self::Paragraph(_))).then_some(corrected)
    }

    fn count_distinct_texts(&self) -> usize {
        let texts: HashSet<String> = self.texts().into_iter().map(|part| part.text).collect();
        texts.len()
    }

    pub fn describe(&self) -> String {
        self.texts()
            .into_iter()
            .map(|PartText { label, text }| match self {
                Self::Paragraph(_) => text,
                Self::Material(_) => format!("{label}: {text}"),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn map_texts(
        self,
        mut change_filled: impl FnMut(&'static str, String) -> String,
    ) -> Option<Self> {
        let mut change = |label, text: String| match text.trim().is_empty() {
            true => text,
            false => change_filled(label, text),
        };
        Some(match self {
            Self::Paragraph(text) => Self::Paragraph(change("text", text)),
            Self::Material(LessonMaterial::Card(id, card)) => {
                Self::Material(LessonMaterial::Card(id, card.map_texts(change)))
            }
            Self::Material(LessonMaterial::Exercise(id, exercise)) => {
                Self::Material(LessonMaterial::Exercise(id, exercise.map_texts(change)?))
            }
        })
    }
}

pub async fn find_parts(
    database: &mut PgConnection,
    inquiry_id: InquiryId,
    explanation: &str,
) -> sqlx::Result<Vec<LessonPart>> {
    let cards = find_cards_of_lesson(&mut *database, inquiry_id).await?;
    let exercises = find_exercises_of_lesson(database, inquiry_id).await?;
    let materials = cards
        .into_iter()
        .map(|(id, card)| LessonMaterial::Card(id, card))
        .chain(
            exercises
                .into_iter()
                .map(|(id, exercise)| LessonMaterial::Exercise(id, exercise)),
        );
    Ok(explanation
        .split(PARAGRAPH_SEPARATOR)
        .map(|paragraph| LessonPart::Paragraph(paragraph.to_owned()))
        .chain(materials.map(LessonPart::Material))
        .collect())
}

pub fn join_paragraphs(parts: &[LessonPart]) -> String {
    parts
        .iter()
        .filter_map(|part| match part {
            LessonPart::Paragraph(text) => Some(text.as_str()),
            LessonPart::Material(_) => None,
        })
        .collect::<Vec<_>>()
        .join(PARAGRAPH_SEPARATOR)
}
