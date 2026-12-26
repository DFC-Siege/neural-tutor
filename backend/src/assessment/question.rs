use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QuizQuestion {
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

#[derive(Clone, Serialize, Deserialize)]
pub struct MatchingPair {
    pub item: String,
    pub matching: String,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QuestionForLearner {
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

impl From<QuizQuestion> for QuestionForLearner {
    fn from(question: QuizQuestion) -> Self {
        match question {
            QuizQuestion::MultipleChoice {
                question, options, ..
            } => Self::MultipleChoice { question, options },
            QuizQuestion::ShortAnswer { question, .. } => Self::ShortAnswer { question },
            QuizQuestion::Calculation { question, unit, .. } => {
                Self::Calculation { question, unit }
            }
            QuizQuestion::Ordering {
                question,
                shuffled_items,
                ..
            } => Self::Ordering {
                question,
                items: shuffled_items,
            },
            QuizQuestion::Matching {
                question,
                pairs,
                shuffled_matches,
                ..
            } => Self::Matching {
                question,
                items: pairs.into_iter().map(|pair| pair.item).collect(),
                matches: shuffled_matches,
            },
            QuizQuestion::Open { question, .. } => Self::Open { question },
        }
    }
}
