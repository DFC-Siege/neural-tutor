use std::collections::HashMap;

use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use time::{Duration, OffsetDateTime};

use super::quiz::{Grade, Verdict};
use crate::{accounts::user::UserId, knowledge_graph::subject::SubjectId};

const PASSING_PERCENTAGE: usize = 75;
const FAILING_PERCENTAGE: usize = 50;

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

#[derive(Serialize)]
pub struct Mastery {
    pub level: MasteryLevel,
    #[serde(with = "time::serde::rfc3339")]
    pub next_review_at: OffsetDateTime,
}

impl MasteryLevel {
    fn after_quiz(self, grades: &[Grade]) -> Self {
        match calculate_score_percentage(grades) {
            PASSING_PERCENTAGE.. => self.raised(),
            FAILING_PERCENTAGE.. => self,
            _ => self.lowered(),
        }
    }

    fn raised(self) -> Self {
        match self {
            Self::Unfamiliar => Self::Learning,
            Self::Learning => Self::Familiar,
            Self::Familiar => Self::Proficient,
            Self::Proficient | Self::Mastered => Self::Mastered,
        }
    }

    fn lowered(self) -> Self {
        match self {
            Self::Unfamiliar | Self::Learning => Self::Unfamiliar,
            Self::Familiar => Self::Learning,
            Self::Proficient => Self::Familiar,
            Self::Mastered => Self::Proficient,
        }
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

fn calculate_score_percentage(grades: &[Grade]) -> usize {
    let points: usize = grades
        .iter()
        .map(|grade| match grade.verdict {
            Verdict::Correct => 100,
            Verdict::PartlyCorrect => 50,
            Verdict::Incorrect => 0,
        })
        .sum();
    points / grades.len().max(1)
}

pub async fn update_mastery(
    database: &mut PgConnection,
    user_id: UserId,
    subject_id: SubjectId,
    grades: &[Grade],
) -> sqlx::Result<Mastery> {
    let current_level = sqlx::query_scalar!(
        r#"
        SELECT level AS "level: MasteryLevel"
        FROM subject_masteries
        WHERE user_id = $1 AND subject_id = $2
        FOR UPDATE
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_optional(&mut *database)
    .await?
    .unwrap_or(MasteryLevel::Unfamiliar);

    let level = current_level.after_quiz(grades);
    let mastery = Mastery {
        level,
        next_review_at: OffsetDateTime::now_utc() + level.review_interval(),
    };
    sqlx::query!(
        r#"
        INSERT INTO subject_masteries (subject_id, user_id, level, next_review_at)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (subject_id)
        DO UPDATE SET level = excluded.level, next_review_at = excluded.next_review_at
        "#,
        subject_id.0,
        user_id.0,
        mastery.level as MasteryLevel,
        mastery.next_review_at,
    )
    .execute(database)
    .await?;
    Ok(mastery)
}

pub async fn find_masteries(
    database: &PgPool,
    user_id: UserId,
) -> sqlx::Result<HashMap<SubjectId, Mastery>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            subject_id AS "subject_id: SubjectId",
            level AS "level: MasteryLevel",
            next_review_at
        FROM subject_masteries
        WHERE user_id = $1
        "#,
        user_id.0,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let mastery = Mastery {
                level: row.level,
                next_review_at: row.next_review_at,
            };
            (row.subject_id, mastery)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grade(verdicts: &[Verdict]) -> Vec<Grade> {
        verdicts
            .iter()
            .map(|&verdict| Grade {
                verdict,
                feedback: String::new(),
            })
            .collect()
    }

    #[test]
    fn mastery_follows_the_quiz_score() {
        use Verdict::*;
        let level = MasteryLevel::Familiar;
        let good = grade(&[Correct, Correct, Correct, Incorrect]);
        let mediocre = grade(&[Correct, PartlyCorrect, Incorrect]);
        let bad = grade(&[Correct, Incorrect, Incorrect]);
        assert_eq!(level.after_quiz(&good), MasteryLevel::Proficient);
        assert_eq!(level.after_quiz(&mediocre), MasteryLevel::Familiar);
        assert_eq!(level.after_quiz(&bad), MasteryLevel::Learning);
    }
}
