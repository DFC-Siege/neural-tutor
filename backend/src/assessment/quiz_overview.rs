use serde::Serialize;
use sqlx::PgPool;
use time::OffsetDateTime;

use super::{
    completed_quiz::{CompletedQuiz, find_completed_quizzes},
    quiz::{Quiz, QuizAnswers, QuizId, find_unfinished_quiz},
    reference_tests::{ReferenceTest, find_reference_tests},
};
use crate::{
    accounts::user::UserId,
    exercises::{
        exercise::{Exercise, ExerciseForLearner},
        grading::Grade,
    },
    knowledge_graph::subject::SubjectId,
    learning::plan::chapter::ChapterId,
};

#[derive(Serialize)]
pub struct QuizOverview {
    unfinished: Option<QuizForLearner>,
    completed: Vec<CompletedQuizForLearner>,
}

#[derive(Serialize)]
pub struct QuizForLearner {
    id: QuizId,
    questions: Vec<ExerciseForLearner>,
    answers: Option<QuizAnswers>,
    reference_tests: Vec<ReferenceTest>,
}

#[derive(Serialize)]
struct CompletedQuizForLearner {
    id: QuizId,
    #[serde(with = "time::serde::rfc3339")]
    completed_at: OffsetDateTime,
    questions: Vec<ExerciseForLearner>,
    answers: Option<QuizAnswers>,
    grades: Vec<Grade>,
}

impl QuizForLearner {
    pub fn new(quiz: Quiz, reference_tests: Vec<ReferenceTest>) -> Self {
        Self {
            id: quiz.id,
            questions: hide_solutions(quiz.questions.0),
            answers: quiz.answers.map(|answers| answers.0),
            reference_tests,
        }
    }
}

impl From<CompletedQuiz> for CompletedQuizForLearner {
    fn from(quiz: CompletedQuiz) -> Self {
        Self {
            id: quiz.id,
            completed_at: quiz.completed_at,
            questions: hide_solutions(quiz.questions.0),
            answers: quiz.answers.map(|answers| answers.0),
            grades: quiz.grades.0,
        }
    }
}

fn hide_solutions(questions: Vec<Exercise>) -> Vec<ExerciseForLearner> {
    questions
        .into_iter()
        .map(ExerciseForLearner::from)
        .collect()
}

pub async fn load_quiz_overview(
    database: &PgPool,
    user_id: UserId,
    subject_id: SubjectId,
    chapter_id: Option<ChapterId>,
) -> sqlx::Result<QuizOverview> {
    let unfinished = match find_unfinished_quiz(database, user_id, subject_id, chapter_id).await? {
        Some(quiz) => {
            let reference_tests = find_reference_tests(database, user_id, subject_id).await?;
            Some(QuizForLearner::new(quiz, reference_tests))
        }
        None => None,
    };
    let completed = find_completed_quizzes(database, user_id, subject_id, chapter_id).await?;
    Ok(QuizOverview {
        unfinished,
        completed: completed.into_iter().map(Into::into).collect(),
    })
}
