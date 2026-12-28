use std::ops::Range;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mistake {
    pub reason: String,
    pub quote: String,
    pub replacement: String,
}

pub fn correct_mistakes(text: &str, mistakes: &[Mistake]) -> Option<String> {
    let mut located_mistakes = mistakes
        .iter()
        .map(|mistake| Some((locate_quote(text, &mistake.quote)?, mistake)))
        .collect::<Option<Vec<_>>>()?;
    located_mistakes.sort_by_key(|(range, _)| range.start);
    let has_overlap = located_mistakes
        .windows(2)
        .any(|neighbors| neighbors[0].0.end > neighbors[1].0.start);
    if has_overlap {
        return None;
    }
    let mut corrected_text = text.to_owned();
    for (range, mistake) in located_mistakes.into_iter().rev() {
        corrected_text.replace_range(range, &mistake.replacement);
    }
    Some(corrected_text)
}

fn locate_quote(text: &str, quote: &str) -> Option<Range<usize>> {
    let start = text.find(quote)?;
    let appears_once = !quote.trim().is_empty() && text.rfind(quote) == Some(start);
    appears_once.then(|| start..start + quote.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn correct(text: &str, replacements: &[(&str, &str)]) -> Option<String> {
        let mistakes: Vec<Mistake> = replacements
            .iter()
            .map(|(quote, replacement)| Mistake {
                quote: (*quote).to_owned(),
                replacement: (*replacement).to_owned(),
                reason: String::new(),
            })
            .collect();
        correct_mistakes(text, &mistakes)
    }

    #[test]
    fn swapped_facts_are_corrected_together() {
        let corrected_text = correct(
            "Mitosis makes four cells, meiosis makes two.",
            &[("two", "four"), ("four", "two")],
        );
        assert_eq!(
            corrected_text.as_deref(),
            Some("Mitosis makes two cells, meiosis makes four.")
        );
    }

    #[test]
    fn nothing_changes_when_a_quote_is_unclear() {
        for replacements in [
            [("Ice", "Snow"), ("ice", "snow")],
            [("Ice", "Snow"), ("Steam", "Vapour")],
            [("Ice is", "Snow is"), ("is cold", "is white")],
            [("Ice", "Snow"), ("", "x")],
        ] {
            assert_eq!(
                correct("Ice is cold. No ice, no rice.", &replacements),
                None
            );
        }
    }
}
