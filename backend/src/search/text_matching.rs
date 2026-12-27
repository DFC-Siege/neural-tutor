use strsim::osa_distance;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

const MAXIMUM_WORD_CHARACTERS: usize = 60;
const KANA_SOUND_MARKS: [char; 2] = ['\u{3099}', '\u{309a}'];
const EXACT_SCORE: f32 = 1.0;
const START_OF_WORD_SCORE: f32 = 0.9;
const PART_OF_WORD_SCORE: f32 = 0.7;
const TYPING_MISTAKE_SCORE: f32 = 0.5;

#[derive(Clone)]
pub struct SearchWords(Vec<String>);

impl SearchWords {
    pub fn parse(text: &str, maximum_words: usize) -> Option<Self> {
        let words: Vec<String> = split_words(&simplify(text))
            .take(maximum_words)
            .map(|word| word.chars().take(MAXIMUM_WORD_CHARACTERS).collect())
            .collect();
        (!words.is_empty()).then_some(Self(words))
    }

    pub fn score_each(&self, text: &str) -> Vec<f32> {
        let text = simplify(text);
        self.0.iter().map(|word| score_word(word, &text)).collect()
    }
}

fn score_word(wanted_word: &str, text: &str) -> f32 {
    let score_in_words = split_words(text)
        .map(|word| {
            if word == wanted_word {
                EXACT_SCORE
            } else if word.starts_with(wanted_word) {
                START_OF_WORD_SCORE
            } else if is_typing_mistake(wanted_word, word) {
                TYPING_MISTAKE_SCORE
            } else {
                0.0
            }
        })
        .fold(0.0, f32::max);
    match text.contains(wanted_word) {
        true => score_in_words.max(PART_OF_WORD_SCORE),
        false => score_in_words,
    }
}

fn is_typing_mistake(wanted_word: &str, word: &str) -> bool {
    let wanted_length = wanted_word.chars().count();
    let length = word.chars().count();
    let allowed_mistakes = match wanted_length {
        0..4 => return false,
        4..8 => 1,
        _ => 2,
    };
    if length + allowed_mistakes < wanted_length {
        return false;
    }
    let start_of_word: String = word.chars().take(wanted_length).collect();
    osa_distance(wanted_word, &start_of_word) <= allowed_mistakes
        || (length <= wanted_length + allowed_mistakes
            && osa_distance(wanted_word, word) <= allowed_mistakes)
}

fn split_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

fn simplify(text: &str) -> String {
    text.nfkd()
        .filter(|&character| !is_combining_mark(character) || KANA_SOUND_MARKS.contains(&character))
        .nfc()
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score(wanted_text: &str, text: &str) -> f32 {
        let words = SearchWords::parse(wanted_text, 5).unwrap();
        words.score_each(text).into_iter().sum()
    }

    #[test]
    fn words_are_recognized_despite_mistakes_and_accents() {
        for (wanted_text, text) in [
            ("entorpy", "Entropy counts arrangements"),
            ("photosynth", "Photosynthesis"),
            ("fotosynthesis", "Photosynthesis"),
            ("gutiar", "Jazz guitar"),
            ("CAFE", "un café"),
            ("水", "お水をください"),
            ("が", "学校が好き"),
        ] {
            assert!(score(wanted_text, text) > 0.0, "{wanted_text}");
        }
        for (wanted_text, text) in [
            ("volcano", "Entropy"),
            ("cat", "car"),
            ("heat", "history"),
            ("が", "か"),
        ] {
            assert_eq!(score(wanted_text, text), 0.0, "{wanted_text}");
        }
        assert!(score("light", "light") > score("light", "lights"));
        assert!(score("light", "lights") > score("light", "right"));
    }
}
