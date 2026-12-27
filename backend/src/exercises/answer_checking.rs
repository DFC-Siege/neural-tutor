use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use super::{
    exercise::Exercise,
    grading::{Grade, Verdict},
};

const ALLOWED_RELATIVE_DEVIATION: f64 = 0.01;
const MINIMUM_WORD_CHARACTERS: usize = 4;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExerciseAnswer {
    MultipleChoice { selected_option: usize },
    ShortAnswer { answer: String },
    Calculation { value: f64 },
    Ordering { items: Vec<String> },
    Matching { matches: Vec<String> },
    Open { answer: String },
}

pub enum CheckedAnswer {
    Graded(Grade),
    NeedsLanguageModel(String),
}

pub fn check_answer(question: &Exercise, answer: &ExerciseAnswer) -> Option<CheckedAnswer> {
    match (question, answer) {
        (
            Exercise::MultipleChoice {
                options,
                correct_option,
                explanation,
                ..
            },
            ExerciseAnswer::MultipleChoice { selected_option },
        ) => {
            let is_correct = selected_option == correct_option;
            let solution = options.get(*correct_option)?;
            Some(grade(judge(is_correct), solution, explanation))
        }
        (
            Exercise::ShortAnswer {
                question,
                accepted_answers,
                explanation,
            },
            ExerciseAnswer::ShortAnswer { answer },
        ) => {
            let is_accepted = accepted_answers
                .iter()
                .any(|accepted_answer| normalize(accepted_answer) == normalize(answer));
            Some(match is_accepted {
                true => grade(Verdict::Correct, answer, explanation),
                false => ask_language_model(question, &accepted_answers.join(" or "), answer),
            })
        }
        (
            Exercise::Calculation {
                solution,
                correct_value,
                unit,
                ..
            },
            ExerciseAnswer::Calculation { value },
        ) => {
            let is_exact = unit.trim().is_empty() && correct_value.fract() == 0.0;
            let allowed_deviation = match is_exact {
                true => 0.0,
                false => correct_value.abs() * ALLOWED_RELATIVE_DEVIATION,
            };
            let is_close = (value - correct_value).abs() <= allowed_deviation;
            let correct_answer = format!("{correct_value} {unit}");
            Some(grade(judge(is_close), correct_answer.trim(), solution))
        }
        (
            Exercise::Ordering {
                ordered_items,
                explanation,
                ..
            },
            ExerciseAnswer::Ordering { items },
        ) => {
            let verdict = judge_parts(items, ordered_items.iter())?;
            Some(grade(verdict, &ordered_items.join(" → "), explanation))
        }
        (
            Exercise::Matching {
                pairs, explanation, ..
            },
            ExerciseAnswer::Matching { matches },
        ) => {
            let verdict = judge_parts(matches, pairs.iter().map(|pair| &pair.matching))?;
            let solution: Vec<String> = pairs
                .iter()
                .map(|pair| format!("{} = {}", pair.item, pair.matching))
                .collect();
            Some(grade(verdict, &solution.join(", "), explanation))
        }
        (
            Exercise::Open {
                question,
                expected_answer,
            },
            ExerciseAnswer::Open { answer },
        ) => Some(ask_language_model(question, expected_answer, answer)),
        _ => None,
    }
}

fn normalize(answer: &str) -> String {
    let answer: String = answer
        .nfkc()
        .filter(|character| !character.is_whitespace())
        .collect();
    let answer = answer.replace("->", "→").replace(['⟶', '⇒'], "→");
    let answer = answer
        .trim_start_matches(['¿', '¡'])
        .trim_end_matches(['.', '!', '?']);
    let is_word = answer.chars().all(char::is_alphabetic)
        && answer.chars().count() >= MINIMUM_WORD_CHARACTERS;
    match is_word {
        true => answer.to_lowercase(),
        false => answer.to_owned(),
    }
}

fn judge(is_correct: bool) -> Verdict {
    match is_correct {
        true => Verdict::Correct,
        false => Verdict::Incorrect,
    }
}

fn judge_parts<'a>(
    answers: &[String],
    solution: impl ExactSizeIterator<Item = &'a String>,
) -> Option<Verdict> {
    let part_count = solution.len();
    if answers.len() != part_count {
        return None;
    }
    let correct_count = answers
        .iter()
        .zip(solution)
        .filter(|(answer, correct_part)| answer == correct_part)
        .count();
    Some(match correct_count {
        count if count == part_count => Verdict::Correct,
        count if count * 2 >= part_count => Verdict::PartlyCorrect,
        _ => Verdict::Incorrect,
    })
}

fn grade(verdict: Verdict, solution: &str, explanation: &str) -> CheckedAnswer {
    let feedback = match verdict {
        Verdict::Correct => explanation.to_owned(),
        Verdict::PartlyCorrect | Verdict::Incorrect => format!("**{solution}**\n\n{explanation}"),
    };
    CheckedAnswer::Graded(Grade { verdict, feedback })
}

fn ask_language_model(question: &str, expected_answer: &str, answer: &str) -> CheckedAnswer {
    CheckedAnswer::NeedsLanguageModel(format!(
        "Question: {question}\nExpected answer: {expected_answer}\nAnswer: {answer}\n\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_match_regardless_of_notation() {
        for (first, second) in [
            ("2 H₂ + O₂ → 2 H₂O", "2H2+O2->2H2O"),
            ("Mizu ", "mizu"),
            ("ＡＢＣ", "ABC"),
            ("¿Cómo estás?", "cómo estás"),
        ] {
            assert_eq!(normalize(first), normalize(second));
        }
        for (first, second) in [("Co", "CO"), ("15", "1.5"), ("-5", "5"), ("Cl-", "Cl")] {
            assert_ne!(normalize(first), normalize(second));
        }
    }

    #[test]
    fn half_of_the_parts_is_partly_correct() {
        let solution = ["a", "b", "c", "d"].map(str::to_owned);
        let judge_answers = |answers: &[&str]| {
            let answers: Vec<String> = answers.iter().map(|&answer| answer.to_owned()).collect();
            judge_parts(&answers, solution.iter())
        };
        assert_eq!(
            judge_answers(&["a", "b", "d", "c"]),
            Some(Verdict::PartlyCorrect)
        );
        assert_eq!(
            judge_answers(&["b", "c", "d", "a"]),
            Some(Verdict::Incorrect)
        );
        assert_eq!(judge_answers(&["a"]), None);
    }

    #[test]
    fn only_measured_values_may_be_rounded() {
        for (correct_value, unit, value, expected) in [
            (18.015, "g", 18.0, Verdict::Correct),
            (18.015, "g", 20.0, Verdict::Incorrect),
            (30.0, "g", 29.94, Verdict::Correct),
            (1003.0, "", 1003.0, Verdict::Correct),
            (1003.0, "", 1000.0, Verdict::Incorrect),
        ] {
            let question = Exercise::Calculation {
                question: "How much?".to_owned(),
                solution: "Divide.".to_owned(),
                correct_value,
                unit: unit.to_owned(),
            };
            match check_answer(&question, &ExerciseAnswer::Calculation { value }) {
                Some(CheckedAnswer::Graded(grade)) => assert_eq!(grade.verdict, expected),
                _ => panic!("calculations are graded without a language model"),
            }
        }
    }
}
