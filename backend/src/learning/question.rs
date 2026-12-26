use crate::{
    knowledge_graph::subject::SubjectTitle,
    server::application_error::{ApplicationError, ApplicationResult},
};

const MAXIMUM_QUESTION_CHARACTERS: usize = 2_000;
const INTRODUCTION_QUESTION: &str = "Where do I start?";

pub struct Question(String);

impl Question {
    pub fn parse(question: &str) -> ApplicationResult<Self> {
        let question = question.trim();
        let has_valid_length =
            (1..=MAXIMUM_QUESTION_CHARACTERS).contains(&question.chars().count());
        has_valid_length
            .then(|| Self(question.to_owned()))
            .ok_or(ApplicationError::InvalidInput(
                "Use a question of 1 to 2000 characters",
            ))
    }

    pub fn from_request(request: &SubjectTitle, subject_title: &SubjectTitle) -> Self {
        match subject_title.is_same_title_as(request) {
            true => Self(INTRODUCTION_QUESTION.to_owned()),
            false => Self(request.as_str().to_owned()),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
