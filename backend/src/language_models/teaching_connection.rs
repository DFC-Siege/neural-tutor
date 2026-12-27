use sqlx::PgPool;

use super::{
    model_choice::{ModelChoice, SharedProvider},
    saved_connection::{SavedConnection, find_connections, find_selected_connection},
    shared_model::{available::find_available_shared_models, task::ModelTask},
};
use crate::{accounts::user::UserId, server::application_error::ApplicationResult};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Suitability {
    Default,
    Suitable,
    Unsuitable,
}

pub async fn find_teaching_connection(
    database: &PgPool,
    user_id: UserId,
) -> ApplicationResult<Option<SavedConnection>> {
    if let Some(selected_connection) = find_selected_connection(database, user_id).await? {
        return Ok(Some(selected_connection));
    }
    let shared_models = find_available_shared_models(database, user_id).await?;
    let find_suitability = |connection: &SavedConnection| match &connection.model.choice {
        ModelChoice::Own(_) => Suitability::Suitable,
        ModelChoice::Shared(SharedProvider::Shared { shared_model_id }) => shared_models
            .iter()
            .find(|model| model.id == *shared_model_id && model.tasks.contains(&ModelTask::Lessons))
            .map_or(Suitability::Unsuitable, |model| match model.is_default {
                true => Suitability::Default,
                false => Suitability::Suitable,
            }),
    };
    Ok(find_connections(database, user_id)
        .await?
        .into_iter()
        .map(|connection| (find_suitability(&connection), connection))
        .filter(|(suitability, _)| *suitability != Suitability::Unsuitable)
        .min_by_key(|(suitability, _)| *suitability)
        .map(|(_, connection)| connection))
}
