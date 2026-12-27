use std::time::Duration;

#[derive(Debug, Clone, Copy)]
pub enum AnswerLength {
    Normal,
    Long,
}

impl AnswerLength {
    pub fn maximum_tokens(self) -> i64 {
        match self {
            Self::Normal => 16_000,
            Self::Long => 32_000,
        }
    }

    pub fn maximum_duration(self) -> Duration {
        match self {
            Self::Normal => Duration::from_secs(5 * 60),
            Self::Long => Duration::from_secs(15 * 60),
        }
    }
}
