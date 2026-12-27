use std::collections::HashSet;

use rand::seq::SliceRandom;
use schemars::JsonSchema;
use serde::Deserialize;

use super::exercise::{Exercise, MatchingPair};

pub const EXERCISE_INSTRUCTIONS: &str = "\
multiple_choice_questions: For telling similar ideas apart. Each has one correct_option and three \
wrong_options that are plausible but clearly wrong.

short_answer_questions: For one word, name, reading, translation or formula that the learner types, \
such as the reading of a Japanese character or a balanced equation. accepted_answers lists every \
correct way to write it in plain text without LaTeX, the best one first.

calculations: For subjects with numbers, such as physics, chemistry or economics. Use new numbers \
instead of those in the material. First work out the solution step by step, then give \
correct_value as a plain number, and the unit or an empty string.

orderings: For steps, events or sentences that have exactly one right order. ordered_items has \
three to six items in the right order.

matchings: For linking terms to meanings, characters to sounds or people to work. Three to six \
pairs, and every matching text belongs to one item only.

open_questions: When the learner should explain a reason in their own words. The \
expected_answer takes one or two sentences.

Every explanation says in one or two sentences why the answer is right. A \
question never gives away its own answer or that of another question. Write formulas as LaTeX \
between dollar signs, like $E = mc^2$, and chemistry like $\\ce{2H2 + O2 -> 2H2O}$, and leave words \
of a foreign language that is being taught in their own script.";

#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExerciseDrafts {
    multiple_choice_questions: Vec<MultipleChoiceDraft>,
    short_answer_questions: Vec<ShortAnswerDraft>,
    calculations: Vec<CalculationDraft>,
    orderings: Vec<OrderingDraft>,
    matchings: Vec<MatchingDraft>,
    open_questions: Vec<OpenDraft>,
}

#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MultipleChoiceDraft {
    question: String,
    correct_option: String,
    wrong_options: Vec<String>,
    explanation: String,
}

#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ShortAnswerDraft {
    question: String,
    accepted_answers: Vec<String>,
    explanation: String,
}

#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CalculationDraft {
    question: String,
    solution: String,
    correct_value: f64,
    unit: String,
}

#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OrderingDraft {
    question: String,
    ordered_items: Vec<String>,
    explanation: String,
}

#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MatchingDraft {
    question: String,
    pairs: Vec<PairDraft>,
    explanation: String,
}

#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PairDraft {
    item: String,
    matching: String,
}

#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OpenDraft {
    question: String,
    expected_answer: String,
}

impl ExerciseDrafts {
    pub fn into_exercises(self) -> Vec<Exercise> {
        let multiple_choice = self.multiple_choice_questions.into_iter();
        let short_answers = self.short_answer_questions.into_iter();
        let orderings = self.orderings.into_iter();
        let matchings = self.matchings.into_iter();
        multiple_choice
            .filter_map(MultipleChoiceDraft::into_exercise)
            .chain(short_answers.filter_map(ShortAnswerDraft::into_exercise))
            .chain(matchings.filter_map(MatchingDraft::into_exercise))
            .chain(orderings.filter_map(OrderingDraft::into_exercise))
            .chain(
                self.calculations
                    .into_iter()
                    .map(CalculationDraft::into_exercise),
            )
            .chain(
                self.open_questions
                    .into_iter()
                    .map(OpenDraft::into_exercise),
            )
            .collect()
    }
}

impl MultipleChoiceDraft {
    fn into_exercise(self) -> Option<Exercise> {
        let mut options = self.wrong_options;
        options.retain(|option| *option != self.correct_option);
        if options.is_empty() {
            return None;
        }
        options.push(self.correct_option.clone());
        let options = shuffled(options);
        let correct_option = options
            .iter()
            .position(|option| *option == self.correct_option)?;
        Some(Exercise::MultipleChoice {
            question: self.question,
            options,
            correct_option,
            explanation: self.explanation,
        })
    }
}

impl ShortAnswerDraft {
    fn into_exercise(mut self) -> Option<Exercise> {
        self.accepted_answers
            .retain(|answer| !answer.trim().is_empty());
        let gives_answer_away = self
            .accepted_answers
            .iter()
            .any(|answer| mentions(&self.question, answer.trim()));
        let is_usable = !self.accepted_answers.is_empty() && !gives_answer_away;
        is_usable.then_some(Exercise::ShortAnswer {
            question: self.question,
            accepted_answers: self.accepted_answers,
            explanation: self.explanation,
        })
    }
}

impl CalculationDraft {
    fn into_exercise(self) -> Exercise {
        Exercise::Calculation {
            question: self.question,
            solution: self.solution,
            correct_value: self.correct_value,
            unit: self.unit,
        }
    }
}

impl OrderingDraft {
    fn into_exercise(self) -> Option<Exercise> {
        has_distinct_texts(self.ordered_items.iter()).then(|| Exercise::Ordering {
            question: self.question,
            shuffled_items: shuffled_differently(&self.ordered_items),
            ordered_items: self.ordered_items,
            explanation: self.explanation,
        })
    }
}

impl MatchingDraft {
    fn into_exercise(self) -> Option<Exercise> {
        let matches: Vec<String> = self
            .pairs
            .iter()
            .map(|pair| pair.matching.clone())
            .collect();
        has_distinct_texts(matches.iter()).then(|| Exercise::Matching {
            question: self.question,
            pairs: self
                .pairs
                .into_iter()
                .map(|PairDraft { item, matching }| MatchingPair { item, matching })
                .collect(),
            shuffled_matches: shuffled(matches),
            explanation: self.explanation,
        })
    }
}

impl OpenDraft {
    fn into_exercise(self) -> Exercise {
        Exercise::Open {
            question: self.question,
            expected_answer: self.expected_answer,
        }
    }
}

fn mentions(question: &str, answer: &str) -> bool {
    let is_boundary =
        |character: Option<char>| character.is_none_or(|character| !character.is_alphanumeric());
    answer.chars().count() > 1
        && question.match_indices(answer).any(|(start, _)| {
            is_boundary(question[..start].chars().next_back())
                && is_boundary(question[start + answer.len()..].chars().next())
        })
}

fn has_distinct_texts<'a>(texts: impl ExactSizeIterator<Item = &'a String>) -> bool {
    let count = texts.len();
    count >= 2 && texts.collect::<HashSet<_>>().len() == count
}

fn shuffled_differently(distinct_texts: &[String]) -> Vec<String> {
    loop {
        let shuffled_texts = shuffled(distinct_texts.to_vec());
        if shuffled_texts != distinct_texts {
            return shuffled_texts;
        }
    }
}

fn shuffled(mut texts: Vec<String>) -> Vec<String> {
    texts.shuffle(&mut rand::rng());
    texts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_that_mention_their_answer_are_recognized() {
        assert!(mentions("Write the word いえ (ie) in hiragana.", "いえ"));
        assert!(!mentions("Write the word for house in hiragana.", "いえ"));
        assert!(!mentions("Which gas is lighter than air?", "He"));
        assert!(!mentions("How do you read あ as a letter?", "a"));
    }
}
