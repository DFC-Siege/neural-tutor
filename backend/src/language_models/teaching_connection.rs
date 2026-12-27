use sqlx::PgPool;

use super::{
    model_choice::{ModelChoice, SharedProvider},
    saved_connection::{SavedConnection, find_connections, find_selected_connection},
    shared_model::{available::find_available_shared_models, task::ModelTask},
};
use crate::{accounts::user::UserId, server::application_error::ApplicationResult};

pub async fn find_teaching_connection(
    database: &PgPool,
    user_id: UserId,
) -> ApplicationResult<Option<SavedConnection>> {
    if let Some(selected_connection) = find_selected_connection(database, user_id).await? {
        return Ok(Some(selected_connection));
    }
    let shared_models = find_available_shared_models(database, user_id).await?;
    let can_teach = |choice: &ModelChoice| match choice {
        ModelChoice::Own(_) => true,
        ModelChoice::Shared(SharedProvider::Shared { shared_model_id }) => shared_models
            .iter()
            .any(|model| model.id == *shared_model_id && model.tasks.contains(&ModelTask::Lessons)),
    };
    Ok(find_connections(database, user_id)
        .await?
        .into_iter()
        .find(|connection| can_teach(&connection.model.choice)))
}
