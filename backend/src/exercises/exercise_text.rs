use super::exercise::{Exercise, MatchingPair};

impl Exercise {
    pub fn map_texts(self, mut change: impl FnMut(&'static str, String) -> String) -> Option<Self> {
        Some(match self {
            Self::MultipleChoice {
                question,
                options,
                correct_option,
                explanation,
            } => Self::MultipleChoice {
                question: change("question", question),
                options: options
                    .into_iter()
                    .enumerate()
                    .map(|(position, option)| match position == correct_option {
                        true => change("correct option", option),
                        false => change("wrong option", option),
                    })
                    .collect(),
                correct_option,
                explanation: change("explanation", explanation),
            },
            Self::ShortAnswer {
                question,
                accepted_answers,
                explanation,
            } => Self::ShortAnswer {
                question: change("question", question),
                accepted_answers: change_all(accepted_answers, "accepted answer", &mut change),
                explanation: change("explanation", explanation),
            },
            Self::Calculation {
                question,
                solution,
                correct_value,
                unit,
            } => Self::Calculation {
                question: change("question", question),
                solution: change("solution", solution),
                correct_value: change("correct number", correct_value.to_string())
                    .trim()
                    .parse()
                    .ok()
                    .filter(|value: &f64| value.is_finite())?,
                unit: change("unit", unit),
            },
            Self::Ordering {
                question,
                shuffled_items,
                ordered_items,
                explanation,
            } => {
                let question = change("question", question);
                let corrected_items = change_all(
                    ordered_items.clone(),
                    "next item in the right order",
                    &mut change,
                );
                Self::Ordering {
                    question,
                    shuffled_items: follow_changes(
                        shuffled_items,
                        &ordered_items,
                        &corrected_items,
                    ),
                    ordered_items: corrected_items,
                    explanation: change("explanation", explanation),
                }
            }
            Self::Matching {
                question,
                pairs,
                shuffled_matches,
                explanation,
            } => {
                let question = change("question", question);
                let matches: Vec<String> = pairs.iter().map(|pair| pair.matching.clone()).collect();
                let pairs: Vec<MatchingPair> = pairs
                    .into_iter()
                    .map(|pair| MatchingPair {
                        item: change("item", pair.item),
                        matching: change("text that belongs to this item", pair.matching),
                    })
                    .collect();
                let corrected_matches: Vec<String> =
                    pairs.iter().map(|pair| pair.matching.clone()).collect();
                Self::Matching {
                    question,
                    pairs,
                    shuffled_matches: follow_changes(
                        shuffled_matches,
                        &matches,
                        &corrected_matches,
                    ),
                    explanation: change("explanation", explanation),
                }
            }
            Self::Open {
                question,
                expected_answer,
            } => Self::Open {
                question: change("question", question),
                expected_answer: change("expected answer", expected_answer),
            },
        })
    }
}

fn change_all(
    texts: Vec<String>,
    label: &'static str,
    change: &mut impl FnMut(&'static str, String) -> String,
) -> Vec<String> {
    texts.into_iter().map(|text| change(label, text)).collect()
}

fn follow_changes(
    shuffled_texts: Vec<String>,
    previous_texts: &[String],
    corrected_texts: &[String],
) -> Vec<String> {
    shuffled_texts
        .into_iter()
        .map(|text| {
            previous_texts
                .iter()
                .position(|previous_text| *previous_text == text)
                .map_or(text, |position| corrected_texts[position].clone())
        })
        .collect()
}
