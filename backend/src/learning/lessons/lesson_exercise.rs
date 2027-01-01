use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    accounts::user::UserId,
    exercises::{
        answer_checking::ExerciseAnswer,
        exercise::{Exercise, ExerciseForLearner},
        exercise_draft::{ExerciseDraft, create_exercises},
        grading::{Grade, grade_answers},
    },
    knowledge_graph::subject::SubjectId,
    learning::inquiry::InquiryId,
    privacy::private::Private,
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

const MAXIMUM_EXERCISES: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct LessonExerciseId(pub Uuid);

#[derive(Serialize)]
pub struct LessonExercise {
    id: LessonExerciseId,
    exercise: ExerciseForLearner,
    latest_attempt: Option<Private<ExerciseAttempt>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExerciseAttempt {
    answer: ExerciseAnswer,
    grade: Grade,
}

pub async fn insert_exercises(
    database: &mut PgConnection,
    user_id: UserId,
    inquiry_id: InquiryId,
    drafts: Vec<ExerciseDraft>,
) -> sqlx::Result<()> {
    for exercise in create_exercises(drafts).into_iter().take(MAXIMUM_EXERCISES) {
        sqlx::query!(
            r#"
            INSERT INTO lesson_exercises (id, user_id, inquiry_id, exercise)
            VALUES ($1, $2, $3, $4)
            "#,
            Uuid::now_v7(),
            user_id.0,
            inquiry_id.0,
            Private(exercise) as _,
        )
        .execute(&mut *database)
        .await?;
    }
    Ok(())
}

pub async fn find_exercises_of_subject(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
) -> sqlx::Result<HashMap<InquiryId, Vec<LessonExercise>>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            lesson_exercises.id AS "id: LessonExerciseId",
            lesson_exercises.inquiry_id AS "inquiry_id: InquiryId",
            lesson_exercises.exercise AS "exercise: Private<Exercise>",
            lesson_exercises.latest_attempt AS "latest_attempt: Private<ExerciseAttempt>"
        FROM lesson_exercises
        JOIN inquiries ON inquiries.id = lesson_exercises.inquiry_id
        WHERE inquiries.user_id = $1 AND inquiries.subject_id = $2
        ORDER BY lesson_exercises.id
        "#,
        user_id.0,
        subject_id.0,
    )
    .fetch_all(database)
    .await?;
    let mut exercises: HashMap<InquiryId, Vec<LessonExercise>> = HashMap::new();
    for row in rows {
        let exercise = LessonExercise {
            id: row.id,
            exercise: row.exercise.0.into(),
            latest_attempt: row.latest_attempt,
        };
        exercises.entry(row.inquiry_id).or_default().push(exercise);
    }
    Ok(exercises)
}

pub async fn find_exercises_of_lesson(
    database: &mut PgConnection,
    inquiry_id: InquiryId,
) -> sqlx::Result<Vec<(LessonExerciseId, Exercise)>> {
    let rows = sqlx::query!(
        r#"
        SELECT id AS "id: LessonExerciseId", exercise AS "exercise: Private<Exercise>"
        FROM lesson_exercises
        WHERE inquiry_id = $1
        ORDER BY id
        "#,
        inquiry_id.0,
    )
    .fetch_all(database)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.id, row.exercise.0))
        .collect())
}

pub async fn replace_exercise(
    database: &mut PgConnection,
    exercise_id: LessonExerciseId,
    exercise: &Exercise,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE lesson_exercises SET exercise = $2, latest_attempt = NULL WHERE id = $1",
        exercise_id.0,
        Private(exercise) as _,
    )
    .execute(database)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn attempt_exercise(
    state: &ApplicationState,
    user_id: UserId,
    exercise_id: LessonExerciseId,
    answer: ExerciseAnswer,
) -> ApplicationResult<Grade> {
    let mut connection = state.database.acquire().await?;
    let exercise = lock_exercise(&mut connection, user_id, exercise_id)
        .await?
        .ok_or(ApplicationError::NotFound)?;
    drop(connection);
    let exercises = [exercise];
    let answers = [answer];
    let grades = grade_answers(state, user_id, &exercises, &answers).await?;
    let [exercise] = exercises;
    let [answer] = answers;
    let grade = grades
        .into_iter()
        .next()
        .ok_or(ApplicationError::NotFound)?;
    let attempt = ExerciseAttempt {
        answer,
        grade: grade.clone(),
    };
    let mut transaction = state.database.begin().await?;
    if lock_exercise(&mut transaction, user_id, exercise_id).await? == Some(exercise) {
        sqlx::query!(
            "UPDATE lesson_exercises SET latest_attempt = $3 WHERE user_id = $1 AND id = $2",
            user_id.0,
            exercise_id.0,
            Private(attempt) as _,
        )
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await?;
    Ok(grade)
}

async fn lock_exercise(
    database: &mut PgConnection,
    user_id: UserId,
    exercise_id: LessonExerciseId,
) -> sqlx::Result<Option<Exercise>> {
    let exercise = sqlx::query_scalar!(
        r#"
        SELECT exercise AS "exercise: Private<Exercise>"
        FROM lesson_exercises
        WHERE user_id = $1 AND id = $2
        FOR UPDATE
        "#,
        user_id.0,
        exercise_id.0,
    )
    .fetch_optional(database)
    .await?;
    Ok(exercise.map(|exercise| exercise.0))
}
