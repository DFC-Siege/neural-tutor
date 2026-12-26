use serde::Serialize;
use time::{Duration, OffsetDateTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "mastery_level", rename_all = "snake_case")]
pub enum MasteryLevel {
    Unfamiliar,
    Learning,
    Familiar,
    Proficient,
    Mastered,
}

impl MasteryLevel {
    pub fn raised(self) -> Self {
        match self {
            Self::Unfamiliar => Self::Learning,
            Self::Learning => Self::Familiar,
            Self::Familiar => Self::Proficient,
            Self::Proficient | Self::Mastered => Self::Mastered,
        }
    }

    pub fn lowered(self) -> Self {
        match self {
            Self::Unfamiliar | Self::Learning => Self::Unfamiliar,
            Self::Familiar => Self::Learning,
            Self::Proficient => Self::Familiar,
            Self::Mastered => Self::Proficient,
        }
    }

    pub fn next_review_at(self) -> OffsetDateTime {
        OffsetDateTime::now_utc() + self.review_interval()
    }

    fn review_interval(self) -> Duration {
        match self {
            Self::Unfamiliar => Duration::days(1),
            Self::Learning => Duration::days(3),
            Self::Familiar => Duration::days(7),
            Self::Proficient => Duration::days(21),
            Self::Mastered => Duration::days(60),
        }
    }
}
