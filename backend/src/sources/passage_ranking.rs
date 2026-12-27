use std::collections::{HashMap, HashSet};

use super::passage::Passage;

const REPETITION_LIMIT: f32 = 1.2;
const LENGTH_INFLUENCE: f32 = 0.75;
const WORD_STEM_CHARACTERS: usize = 6;

pub fn take_most_relevant(
    passages: Vec<Passage>,
    query: &str,
    maximum_count: usize,
) -> Vec<Passage> {
    let wanted_words: HashSet<String> = split_into_stems(query).collect();
    let word_lists: Vec<Vec<String>> = passages
        .iter()
        .map(|passage| split_into_stems(&passage.content).collect())
        .collect();
    let word_weights = weigh_words(&wanted_words, &word_lists);
    let total_length: usize = word_lists.iter().map(Vec::len).sum();
    let average_length = (total_length as f32 / word_lists.len().max(1) as f32).max(1.0);
    let mut scored_passages: Vec<(f32, Passage)> = word_lists
        .iter()
        .map(|words| score_words(words, &word_weights, average_length))
        .zip(passages)
        .collect();
    scored_passages.sort_by(|(first, _), (second, _)| second.total_cmp(first));
    scored_passages
        .into_iter()
        .take(maximum_count)
        .map(|(_, passage)| passage)
        .collect()
}

fn weigh_words<'a>(
    wanted_words: &'a HashSet<String>,
    word_lists: &[Vec<String>],
) -> HashMap<&'a str, f32> {
    let passage_count = word_lists.len() as f32;
    wanted_words
        .iter()
        .map(|word| {
            let matches = word_lists.iter().filter(|words| words.contains(word));
            let match_count = matches.count() as f32;
            let rarity = (passage_count - match_count + 0.5) / (match_count + 0.5);
            (word.as_str(), (1.0 + rarity).ln())
        })
        .collect()
}

fn score_words(words: &[String], word_weights: &HashMap<&str, f32>, average_length: f32) -> f32 {
    let relative_length = words.len() as f32 / average_length;
    let length_penalty = 1.0 - LENGTH_INFLUENCE + LENGTH_INFLUENCE * relative_length;
    word_weights
        .iter()
        .map(|(wanted_word, weight)| {
            let count = words.iter().filter(|word| word == wanted_word).count() as f32;
            weight * count * (REPETITION_LIMIT + 1.0) / (count + REPETITION_LIMIT * length_penalty)
        })
        .sum()
}

fn split_into_stems(text: &str) -> impl Iterator<Item = String> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            word.chars()
                .flat_map(char::to_lowercase)
                .take(WORD_STEM_CHARACTERS)
                .collect()
        })
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::sources::{passage::PassageId, source::SourceId};

    #[test]
    fn rare_words_of_the_question_decide_which_passage_comes_first() {
        let passages = [
            "The heat of the day is the heat of the sun.",
            "The engine turns heat into motion.",
            "The arrangements of particles are counted by entropy.",
        ];
        let passages = passages.map(|content| Passage {
            id: PassageId(Uuid::now_v7()),
            source_id: SourceId(Uuid::nil()),
            source_title: "Heat".to_owned(),
            content: content.to_owned(),
        });
        let query = "What are the arranged particles?";
        let found_passages = take_most_relevant(passages.to_vec(), query, 2);
        assert_eq!(found_passages.len(), 2);
        assert!(found_passages[0].content.contains("entropy"));
        assert_eq!(take_most_relevant(passages.to_vec(), "?", 5).len(), 3);
    }
}
