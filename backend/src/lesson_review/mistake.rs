use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mistake {
    pub quote: String,
    pub replacement: String,
    pub reason: String,
}

pub struct CorrectedText {
    pub text: String,
    pub corrected_mistakes: Vec<Mistake>,
}

pub fn correct_mistakes(text: &str, mistakes: Vec<Mistake>) -> CorrectedText {
    let mut corrected_text = text.to_owned();
    let mut corrected_mistakes = Vec::new();
    for mistake in mistakes {
        let is_change = mistake.quote != mistake.replacement && !mistake.quote.trim().is_empty();
        if is_change && corrected_text.matches(&mistake.quote).count() == 1 {
            corrected_text = corrected_text.replace(&mistake.quote, &mistake.replacement);
            corrected_mistakes.push(mistake);
        }
    }
    CorrectedText {
        text: corrected_text,
        corrected_mistakes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replace(quote: &str, replacement: &str) -> Mistake {
        Mistake {
            quote: quote.to_owned(),
            replacement: replacement.to_owned(),
            reason: String::new(),
        }
    }

    #[test]
    fn only_a_quote_that_appears_exactly_once_is_corrected() {
        let correction = correct_mistakes(
            "Water boils at 90 °C. Ice is ice.",
            vec![
                replace("90 °C", "100 °C"),
                replace("ce", "x"),
                replace("Steam", "Vapour"),
                replace("Ice is ice", "Ice is ice"),
                replace("", "x"),
            ],
        );
        assert_eq!(correction.text, "Water boils at 100 °C. Ice is ice.");
        assert_eq!(correction.corrected_mistakes, [replace("90 °C", "100 °C")]);
    }
}
