const SEPARATOR: char = '>';

pub const CATEGORY_INSTRUCTIONS: &str = "\
category of a practice card: The kind of card and a small group within it, as one text such as \
Characters > K-row, Characters > Vowels, Words > Food or Phrases > Greetings. The kind is one or two \
words in the plural, and the group is short too, both in the language of the lesson. Never mix \
kinds. A group has about four to ten cards that are good to learn together. Reuse the categories of \
the cards the learner already has when they fit, and give the cards of a group in their natural \
order.";

pub fn normalize_category(category: &str) -> String {
    let names: Vec<&str> = category
        .split(SEPARATOR)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .take(2)
        .collect();
    names.join(" > ")
}

pub fn has_group(category: &str) -> bool {
    category.contains(SEPARATOR)
}

pub fn add_group(category: &str, suggestion: &str) -> Option<String> {
    let suggestion = normalize_category(suggestion);
    let (suggested_kind, group) = suggestion.split_once(SEPARATOR)?;
    let kind = Some(category.trim()).filter(|kind| !kind.is_empty());
    Some(normalize_category(&format!(
        "{}{SEPARATOR}{group}",
        kind.unwrap_or(suggested_kind)
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_have_a_kind_and_at_most_one_group() {
        for (written, expected) in [
            (" Characters>K-row ", "Characters > K-row"),
            ("Characters", "Characters"),
            ("Words > ", "Words"),
            ("Words > Food > Fruit", "Words > Food"),
            (" > ", ""),
        ] {
            assert_eq!(normalize_category(written), expected);
        }
    }

    #[test]
    fn a_card_keeps_its_kind_when_it_gets_a_group() {
        for (category, suggestion, expected) in [
            ("Characters", "Kana > K-row", Some("Characters > K-row")),
            ("", "Kana > K-row", Some("Kana > K-row")),
            ("Characters", "Characters", None),
        ] {
            assert_eq!(add_group(category, suggestion).as_deref(), expected);
        }
    }
}
