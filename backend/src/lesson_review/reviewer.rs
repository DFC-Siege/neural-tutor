use std::time::Duration;

use tokio::time::sleep;
use tracing::{error, info, warn};

use super::{
    lesson_check::check_lesson, lesson_to_review::find_unreviewed_lesson,
    review_outcome::record_failed_attempt,
};
use crate::{
    accounts::user::UserId,
    language_models::{
        language_model::LanguageModel,
        model_purpose::{ModelPurpose, pause_purpose},
    },
    server::{application_error::ApplicationResult, application_state::ApplicationState},
};

const PAUSE_WITHOUT_LESSONS: Duration = Duration::from_secs(30);

#[derive(Debug, PartialEq, Eq)]
pub enum ReviewProgress {
    LessonReviewed,
    NothingToReview,
}

pub async fn review_lessons_continuously(state: ApplicationState) {
    loop {
        match review_next_lesson(&state).await {
            Ok(ReviewProgress::LessonReviewed) => {}
            Ok(ReviewProgress::NothingToReview) => sleep(PAUSE_WITHOUT_LESSONS).await,
            Err(error) => {
                error!(error = %error.describe_for_log(), "could not review lessons");
                sleep(PAUSE_WITHOUT_LESSONS).await;
            }
        }
    }
}

pub async fn review_next_lesson(state: &ApplicationState) -> ApplicationResult<ReviewProgress> {
    let mut progress = ReviewProgress::NothingToReview;
    for key in state.unlocked_content.list_keys() {
        let review = review_next_lesson_of_user(state, key.owner);
        match key.while_unlocked(review).await {
            Ok(ReviewProgress::LessonReviewed) => progress = ReviewProgress::LessonReviewed,
            Ok(_) => {}
            Err(error) => {
                error!(error = %error.describe_for_log(), "could not work for one learner");
            }
        }
    }
    Ok(progress)
}

async fn review_next_lesson_of_user(
    state: &ApplicationState,
    user_id: UserId,
) -> ApplicationResult<ReviewProgress> {
    let database = &state.database;
    let Some(lesson) = find_unreviewed_lesson(database, user_id).await? else {
        return Ok(ReviewProgress::NothingToReview);
    };
    let purpose = ModelPurpose::LessonReview;
    let Some(language_model) = LanguageModel::for_background_work(state, user_id, purpose).await?
    else {
        return Ok(ReviewProgress::NothingToReview);
    };
    record_failed_attempt(database, &lesson).await?;
    match check_lesson(database, &language_model, &lesson).await {
        Ok(outcome) => info!(?outcome, "reviewed a lesson"),
        Err(error) => {
            warn!(error = %error.describe_for_log(), "could not review a lesson");
            pause_purpose(database, user_id, purpose).await?;
        }
    }
    Ok(ReviewProgress::LessonReviewed)
}
