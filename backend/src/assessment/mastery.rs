use std::collections::HashMap;

use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;

use crate::{
    accounts::user::UserId,
    exercises::grading::{Grade, Verdict},
    knowledge_graph::{mastery_level::MasteryLevel, subject::SubjectId},
};

const PASSING_PERCENTAGE: usize = 75;
const FAILING_PERCENTAGE: usize = 50;

#[derive(Serialize)]
pub struct Mastery {
    pub level: MasteryLevel,
    #[serde(with = "time::serde::rfc3339")]
    pub next_review_at: OffsetDateTime,
}

fn choose_level_after_quiz(level: MasteryLevel, grades: &[Grade]) -> MasteryLevel {
    match calculate_score_percentage(grades) {
        PASSING_PERCENTAGE.. => level.raised(),
        FAILING_PERCENTAGE.. => level,
        _ => level.lowered(),
    }
}

pub fn is_passed(grades: &[Grade]) -> bool {
    calculate_score_percentage(grades) >= PASSING_PERCENTAGE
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

    let level = choose_level_after_quiz(current_level, grades);
    let mastery = Mastery {
        level,
        next_review_at: level.next_review_at(),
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
        assert_eq!(
            choose_level_after_quiz(level, &good),
            MasteryLevel::Proficient
        );
        assert_eq!(
            choose_level_after_quiz(level, &mediocre),
            MasteryLevel::Familiar
        );
        assert_eq!(choose_level_after_quiz(level, &bad), MasteryLevel::Learning);
    }
}
