use schemars::JsonSchema;
use serde::Deserialize;

use super::{
    lesson_part::{LessonPart, PartText},
    mistake::{Mistake, correct_mistakes},
};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FoundMistake {
    pub reason: String,
    pub text_number: usize,
    pub quote: String,
    pub replacement: String,
}

#[derive(Debug)]
pub struct PartCorrection {
    pub position: usize,
    pub original: LessonPart,
    pub corrected: LessonPart,
    pub mistakes: Vec<Mistake>,
}

pub fn describe_numbered_texts(parts: &[LessonPart]) -> String {
    let mut numbers = 1..;
    parts
        .iter()
        .map(|part| {
            let texts: String = part
                .texts()
                .into_iter()
                .zip(numbers.by_ref())
                .map(|(PartText { label, text }, number)| format!("#{number} {label}: {text}\n"))
                .collect();
            format!("{}\n{texts}\n", part.title())
        })
        .collect()
}

pub fn correct_parts(parts: &[LessonPart], found_mistakes: &[FoundMistake]) -> Vec<PartCorrection> {
    let mut next_number = 1;
    parts
        .iter()
        .enumerate()
        .filter_map(|(position, original)| {
            let texts = original.texts();
            let first_number = next_number;
            next_number += texts.len();
            let mut corrected_texts = Vec::new();
            let mut mistakes = Vec::new();
            for (PartText { text, .. }, number) in texts.into_iter().zip(first_number..) {
                let mistakes_in_text: Vec<Mistake> = found_mistakes
                    .iter()
                    .filter(|mistake| mistake.text_number == number)
                    .map(FoundMistake::to_mistake)
                    .collect();
                corrected_texts.push(correct_mistakes(&text, &mistakes_in_text)?);
                mistakes.extend(mistakes_in_text);
            }
            if mistakes.is_empty() {
                return None;
            }
            Some(PartCorrection {
                position,
                corrected: original.replace_texts(corrected_texts)?,
                original: original.clone(),
                mistakes,
            })
        })
        .collect()
}

impl FoundMistake {
    fn to_mistake(&self) -> Mistake {
        Mistake {
            reason: self.reason.clone(),
            quote: self.quote.clone(),
            replacement: self.replacement.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::{
        exercises::exercise::Exercise,
        learning::lessons::lesson_exercise::LessonExerciseId,
        lesson_review::lesson_part::LessonMaterial,
        practice::{card_text::CardText, practice_card::PracticeCardId},
    };

    fn found(text_number: usize, quote: &str, replacement: &str) -> FoundMistake {
        FoundMistake {
            reason: String::new(),
            text_number,
            quote: quote.to_owned(),
            replacement: replacement.to_owned(),
        }
    }

    fn exercise(exercise: Exercise) -> LessonPart {
        LessonPart::Material(LessonMaterial::Exercise(
            LessonExerciseId(Uuid::nil()),
            exercise,
        ))
    }

    #[test]
    fn mistakes_change_only_the_text_with_their_number() {
        let parts = ["Ice is hot.", "Ice is hot."].map(|text| LessonPart::Paragraph(text.into()));
        let corrections = correct_parts(&parts, &[found(2, "hot", "cold")]);
        assert_eq!(corrections.len(), 1);
        assert_eq!(corrections[0].position, 1);
        assert_eq!(corrections[0].corrected.describe(), "Ice is cold.");
        assert!(correct_parts(&parts, &[found(2, "warm", "cold"), found(9, "hot", "")]).is_empty());
    }

    #[test]
    fn an_item_is_corrected_everywhere_in_its_exercise() {
        let items = |texts: [&str; 2]| texts.map(str::to_owned).to_vec();
        let part = exercise(Exercise::Ordering {
            question: "Order them.".to_owned(),
            shuffled_items: items(["head", "body"]),
            ordered_items: items(["body", "head"]),
            explanation: String::new(),
        });
        let corrections = correct_parts(std::slice::from_ref(&part), &[found(2, "body", "middle")]);
        let corrected = exercise(Exercise::Ordering {
            question: "Order them.".to_owned(),
            shuffled_items: items(["head", "middle"]),
            ordered_items: items(["middle", "head"]),
            explanation: String::new(),
        });
        assert_eq!(corrections[0].corrected, corrected);
        for replacement in ["head", ""] {
            let mistakes = [found(2, "body", replacement)];
            assert!(correct_parts(std::slice::from_ref(&part), &mistakes).is_empty());
        }
    }

    #[test]
    fn equal_texts_of_a_card_are_corrected_separately() {
        let card = |back: &str| {
            let card = CardText {
                language_code: Some("fr-FR".to_owned()),
                front: "pain".to_owned(),
                back: back.to_owned(),
                pronunciation: String::new(),
                example: String::new(),
                example_translation: String::new(),
            };
            LessonPart::Material(LessonMaterial::Card(PracticeCardId(Uuid::nil()), card))
        };
        let corrections = correct_parts(&[card("pain")], &[found(2, "pain", "bread")]);
        assert_eq!(corrections[0].corrected, card("bread"));
    }

    #[test]
    fn a_wrong_number_can_only_become_another_number() {
        let part = exercise(Exercise::Calculation {
            question: "2 + 2?".to_owned(),
            solution: "The sum is 4.".to_owned(),
            correct_value: 5.0,
            unit: String::new(),
        });
        let corrections = correct_parts(std::slice::from_ref(&part), &[found(3, "5", "4")]);
        assert!(
            corrections[0]
                .corrected
                .describe()
                .contains("correct number: 4")
        );
        assert!(correct_parts(&[part], &[found(3, "5", "four")]).is_empty());
    }
}
