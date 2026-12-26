use serde::Deserialize;

use crate::server::application_error::{ApplicationError, ApplicationResult};

const MAXIMUM_QUOTE_CHARACTERS: usize = 20_000;

#[derive(Deserialize)]
pub struct PassageRequest {
    start_position: i32,
    end_position: i32,
    quote: String,
}

pub struct SelectedPassage {
    pub start_position: i32,
    pub end_position: i32,
    pub quote: String,
}

impl TryFrom<PassageRequest> for SelectedPassage {
    type Error = ApplicationError;

    fn try_from(request: PassageRequest) -> ApplicationResult<Self> {
        let PassageRequest {
            start_position,
            end_position,
            quote,
        } = request;
        let is_valid_range = 0 <= start_position && start_position < end_position;
        let is_valid_quote =
            !quote.trim().is_empty() && quote.chars().count() <= MAXIMUM_QUOTE_CHARACTERS;
        if !is_valid_range || !is_valid_quote {
            return Err(ApplicationError::InvalidInput("Select some text first"));
        }
        Ok(Self {
            start_position,
            end_position,
            quote,
        })
    }
}
