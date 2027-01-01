use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Exercise {
    MultipleChoice {
        question: String,
        options: Vec<String>,
        correct_option: usize,
        explanation: String,
    },
    ShortAnswer {
        question: String,
        accepted_answers: Vec<String>,
        explanation: String,
    },
    Calculation {
        question: String,
        solution: String,
        correct_value: f64,
        unit: String,
    },
    Ordering {
        question: String,
        shuffled_items: Vec<String>,
        ordered_items: Vec<String>,
        explanation: String,
    },
    Matching {
        question: String,
        pairs: Vec<MatchingPair>,
        shuffled_matches: Vec<String>,
        explanation: String,
    },
    Open {
        question: String,
        expected_answer: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchingPair {
    pub item: String,
    pub matching: String,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExerciseForLearner {
    MultipleChoice {
        question: String,
        options: Vec<String>,
    },
    ShortAnswer {
        question: String,
    },
    Calculation {
        question: String,
        unit: String,
    },
    Ordering {
        question: String,
        items: Vec<String>,
    },
    Matching {
        question: String,
        items: Vec<String>,
        matches: Vec<String>,
    },
    Open {
        question: String,
    },
}

impl From<Exercise> for ExerciseForLearner {
    fn from(question: Exercise) -> Self {
        match question {
            Exercise::MultipleChoice {
                question, options, ..
            } => Self::MultipleChoice { question, options },
            Exercise::ShortAnswer { question, .. } => Self::ShortAnswer { question },
            Exercise::Calculation { question, unit, .. } => Self::Calculation { question, unit },
            Exercise::Ordering {
                question,
                shuffled_items,
                ..
            } => Self::Ordering {
                question,
                items: shuffled_items,
            },
            Exercise::Matching {
                question,
                pairs,
                shuffled_matches,
                ..
            } => Self::Matching {
                question,
                items: pairs.into_iter().map(|pair| pair.item).collect(),
                matches: shuffled_matches,
            },
            Exercise::Open { question, .. } => Self::Open { question },
        }
    }
}
