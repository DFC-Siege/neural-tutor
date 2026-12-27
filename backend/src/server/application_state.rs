use std::sync::Arc;

use sqlx::PgPool;

use super::configuration::Configuration;
use crate::privacy::unlocked_content::UnlockedContent;

#[derive(Clone)]
pub struct ApplicationState {
    pub database: PgPool,
    pub configuration: Arc<Configuration>,
    pub unlocked_content: UnlockedContent,
}

impl ApplicationState {
    pub fn new(database: PgPool, configuration: Configuration) -> Self {
        Self {
            database,
            configuration: Arc::new(configuration),
            unlocked_content: UnlockedContent::default(),
        }
    }
}
