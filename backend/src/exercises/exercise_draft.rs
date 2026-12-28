use std::collections::HashSet;

use rand::seq::SliceRandom;
use schemars::JsonSchema;
use serde::Deserialize;
use tracing::warn;

use super::exercise::{Exercise, MatchingPair};

pub const EXERCISE_INSTRUCTIONS: &str = "\
Every exercise has a kind, which decides what goes into answers and other_texts:
- multiple_choice: For telling similar ideas apart. answers has the one correct option, and \
other_texts three wrong options that are plausible but clearly wrong.
- short_answer: For one word, name, reading, translation or formula that the learner types, such as \
the reading of a Japanese character or a balanced equation. answers lists every correct way to \
write it in plain text without LaTeX, the best one first.
- calculation: For subjects with numbers, such as physics, chemistry or economics. Use new numbers \
instead of those in the material. First work out the solution step by step in explanation, then \
give the result in answers as one plain number with a point for decimals, such as 1250.5, and its \
unit in unit.
- ordering: For steps, events or sentences that have exactly one right order. answers has three to \
six items in the right order.
- matching: For linking terms to meanings, characters to sounds or people to work. other_texts has \
three to six items, and answers the text that belongs to each of them, in the same order. Every \
answer belongs to one item only.
- open: When the learner should explain a reason in their own words. answers has one expected \
answer of one or two sentences.

Leave other_texts and unit empty for the kinds that do not mention them. Except for a calculation, every \
explanation says in one or two sentences why the answer is right. A \
question never gives away its own answer or that of another question. Write formulas as LaTeX \
between dollar signs, like $E = mc^2$, and chemistry like $\\ce{2H2 + O2 -> 2H2O}$, and leave words \
of a foreign language that is being taught in their own script.";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExerciseDrafts {
    pub exercises: Vec<ExerciseDraft>,
}

#[derive(Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExerciseDraft {
    kind: ExerciseKind,
    question: String,
    other_texts: Vec<String>,
    explanation: String,
    answers: Vec<String>,
    unit: String,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum ExerciseKind {
    MultipleChoice,
    ShortAnswer,
    Matching,
    Ordering,
    Calculation,
    Open,
}

pub fn create_exercises(mut drafts: Vec<ExerciseDraft>) -> Vec<Exercise> {
    drafts.sort_by_key(|draft| draft.kind);
    let draft_count = drafts.len();
    let exercises: Vec<_> = drafts
        .into_iter()
        .filter_map(ExerciseDraft::into_exercise)
        .collect();
    if exercises.len() < draft_count {
        let count = draft_count - exercises.len();
        warn!(count, "left out exercises that cannot be used");
    }
    exercises
}

impl ExerciseDraft {
    fn into_exercise(self) -> Option<Exercise> {
        match self.kind {
            ExerciseKind::MultipleChoice => self.into_multiple_choice(),
            ExerciseKind::ShortAnswer => self.into_short_answer(),
            ExerciseKind::Matching => self.into_matching(),
            ExerciseKind::Ordering => self.into_ordering(),
            ExerciseKind::Calculation => self.into_calculation(),
            ExerciseKind::Open => self.into_open(),
        }
    }

    fn into_multiple_choice(self) -> Option<Exercise> {
        let correct_text = self.answers.into_iter().next()?;
        let mut options = self.other_texts;
        options.retain(|option| *option != correct_text);
        if options.is_empty() {
            return None;
        }
        options.push(correct_text.clone());
        let options = shuffled(options);
        let correct_option = options.iter().position(|option| *option == correct_text)?;
        Some(Exercise::MultipleChoice {
            question: self.question,
            options,
            correct_option,
            explanation: self.explanation,
        })
    }

    fn into_short_answer(mut self) -> Option<Exercise> {
        self.answers.retain(|answer| !answer.trim().is_empty());
        let gives_answer_away = self
            .answers
            .iter()
            .any(|answer| mentions(&self.question, answer.trim()));
        let is_usable = !self.answers.is_empty() && !gives_answer_away;
        is_usable.then_some(Exercise::ShortAnswer {
            question: self.question,
            accepted_answers: self.answers,
            explanation: self.explanation,
        })
    }

    fn into_calculation(self) -> Option<Exercise> {
        let correct_value = read_number(self.answers.first()?)?;
        Some(Exercise::Calculation {
            question: self.question,
            solution: self.explanation,
            correct_value,
            unit: self.unit,
        })
    }

    fn into_ordering(self) -> Option<Exercise> {
        has_distinct_texts(self.answers.iter()).then(|| Exercise::Ordering {
            question: self.question,
            shuffled_items: shuffled_differently(&self.answers),
            ordered_items: self.answers,
            explanation: self.explanation,
        })
    }

    fn into_matching(self) -> Option<Exercise> {
        let is_usable =
            self.other_texts.len() == self.answers.len() && has_distinct_texts(self.answers.iter());
        is_usable.then(|| Exercise::Matching {
            question: self.question,
            shuffled_matches: shuffled(self.answers.clone()),
            pairs: self
                .other_texts
                .into_iter()
                .zip(self.answers)
                .map(|(item, matching)| MatchingPair { item, matching })
                .collect(),
            explanation: self.explanation,
        })
    }

    fn into_open(self) -> Option<Exercise> {
        let expected_answer = self.answers.into_iter().next()?;
        Some(Exercise::Open {
            question: self.question,
            expected_answer,
        })
    }
}

fn read_number(text: &str) -> Option<f64> {
    let text = text.replace('$', " ").replace('−', "-");
    let number = text.split_whitespace().next()?;
    let number = match number.split_once(',') {
        Some((_, decimals)) if decimals.len() == 3 => return None,
        _ => number.replace(',', "."),
    };
    number.parse().ok().filter(|value: &f64| value.is_finite())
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

    fn draft(kind: ExerciseKind, other_texts: &[&str], answers: &[&str]) -> ExerciseDraft {
        let to_texts = |texts: &[&str]| texts.iter().map(|text| (*text).to_owned()).collect();
        ExerciseDraft {
            kind,
            question: "Question".to_owned(),
            other_texts: to_texts(other_texts),
            explanation: String::new(),
            answers: to_texts(answers),
            unit: String::new(),
        }
    }

    #[test]
    fn numbers_are_read_unless_they_are_ambiguous() {
        for (text, number) in [
            ("12.5", Some(12.5)),
            ("12,5", Some(12.5)),
            ("$−3$", Some(-3.0)),
            ("12 m/s", Some(12.0)),
            ("1,000", None),
            ("1/3", None),
            ("inf", None),
        ] {
            assert_eq!(read_number(text), number, "{text}");
        }
    }

    #[test]
    fn unusable_exercises_are_left_out() {
        let exercises = create_exercises(vec![
            draft(ExerciseKind::Open, &[], &["Because"]),
            draft(ExerciseKind::Calculation, &[], &["many"]),
            draft(ExerciseKind::Matching, &["a", "b", "c"], &["1", "2"]),
            draft(ExerciseKind::Matching, &["a", "b"], &["1", "2"]),
        ]);
        assert!(matches!(
            exercises.as_slice(),
            [Exercise::Matching { pairs, .. }, Exercise::Open { .. }]
                if pairs[0].item == "a" && pairs[0].matching == "1"
        ));
    }

    #[test]
    fn questions_that_mention_their_answer_are_recognized() {
        assert!(mentions("Write the word いえ (ie) in hiragana.", "いえ"));
        assert!(!mentions("Write the word for house in hiragana.", "いえ"));
        assert!(!mentions("Which gas is lighter than air?", "He"));
        assert!(!mentions("How do you read あ as a letter?", "a"));
    }
}
