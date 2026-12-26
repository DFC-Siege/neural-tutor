use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;

use super::{
    question::QuizQuestion,
    quiz::{Grade, Verdict},
};

const ALLOWED_RELATIVE_DEVIATION: f64 = 0.01;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QuizAnswer {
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

pub fn check_answer(question: &QuizQuestion, answer: &QuizAnswer) -> Option<CheckedAnswer> {
    match (question, answer) {
        (
            QuizQuestion::MultipleChoice {
                options,
                correct_option,
                explanation,
                ..
            },
            QuizAnswer::MultipleChoice { selected_option },
        ) => {
            let is_correct = selected_option == correct_option;
            let solution = options.get(*correct_option)?;
            Some(grade(judge(is_correct), solution, explanation))
        }
        (
            QuizQuestion::ShortAnswer {
                question,
                accepted_answers,
                explanation,
            },
            QuizAnswer::ShortAnswer { answer },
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
            QuizQuestion::Calculation {
                solution,
                correct_value,
                unit,
                ..
            },
            QuizAnswer::Calculation { value },
        ) => {
            let deviation = (value - correct_value).abs();
            let is_close = deviation <= correct_value.abs() * ALLOWED_RELATIVE_DEVIATION;
            let correct_answer = format!("{correct_value} {unit}");
            Some(grade(judge(is_close), correct_answer.trim(), solution))
        }
        (
            QuizQuestion::Ordering {
                ordered_items,
                explanation,
                ..
            },
            QuizAnswer::Ordering { items },
        ) => {
            let verdict = judge_parts(items, ordered_items.iter())?;
            Some(grade(verdict, &ordered_items.join(" → "), explanation))
        }
        (
            QuizQuestion::Matching {
                pairs, explanation, ..
            },
            QuizAnswer::Matching { matches },
        ) => {
            let verdict = judge_parts(matches, pairs.iter().map(|pair| &pair.matching))?;
            let solution: Vec<String> = pairs
                .iter()
                .map(|pair| format!("{} = {}", pair.item, pair.matching))
                .collect();
            Some(grade(verdict, &solution.join(", "), explanation))
        }
        (
            QuizQuestion::Open {
                question,
                expected_answer,
            },
            QuizAnswer::Open { answer },
        ) => Some(ask_language_model(question, expected_answer, answer)),
        _ => None,
    }
}

fn normalize(answer: &str) -> String {
    answer
        .nfkc()
        .flat_map(char::to_lowercase)
        .map(|character| match character {
            '→' | '⟶' | '⇒' => '>',
            character => character,
        })
        .filter(|character| {
            !character.is_whitespace()
                && !matches!(character, '-' | '=' | '.' | '!' | '?' | '¿' | '¡')
        })
        .collect()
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
            ("ＡＢＣ", "abc"),
        ] {
            assert_eq!(normalize(first), normalize(second));
        }
        assert_ne!(normalize("Co"), normalize("CO2"));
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
    fn rounded_calculations_are_correct() {
        let question = QuizQuestion::Calculation {
            question: "How much?".to_owned(),
            solution: "Divide.".to_owned(),
            correct_value: 18.015,
            unit: "g".to_owned(),
        };
        let find_verdict = |value| match check_answer(&question, &QuizAnswer::Calculation { value })
        {
            Some(CheckedAnswer::Graded(grade)) => Some(grade.verdict),
            _ => None,
        };
        assert_eq!(find_verdict(18.0), Some(Verdict::Correct));
        assert_eq!(find_verdict(20.0), Some(Verdict::Incorrect));
    }
}
