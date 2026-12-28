use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::{
    accounts::user::UserId, knowledge_graph::subject::SubjectId, privacy::private::Private,
};

#[derive(Default, Serialize, Deserialize)]
pub struct PracticeChoice {
    way: PracticeWay,
    categories: Vec<String>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum PracticeWay {
    #[default]
    Recognize,
    Recall,
    Type,
}

pub async fn find_practice_choice(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<PracticeChoice> {
    let choice = sqlx::query_scalar!(
        r#"
        SELECT choice AS "choice: Private<PracticeChoice>"
        FROM practice_choices
        WHERE user_id = $1 AND subject_id = $2
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_optional(database)
    .await?;
    Ok(choice.map(|choice| choice.0).unwrap_or_default())
}

pub async fn save_practice_choice(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    choice: &PracticeChoice,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO practice_choices (subject_id, user_id, choice)
        SELECT id, user_id, $3 FROM subjects WHERE user_id = $1 AND id = $2
        ON CONFLICT (subject_id) DO UPDATE SET choice = excluded.choice
        "#,
        user_id.0,
        subject_id.0,
        Private(choice) as _,
    )
    .execute(database)
    .await?;
    Ok(())
}
