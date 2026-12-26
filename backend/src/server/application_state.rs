use std::sync::Arc;

use sqlx::PgPool;

use super::configuration::Configuration;

#[derive(Clone)]
pub struct ApplicationState {
    pub database: PgPool,
    pub configuration: Arc<Configuration>,
}

impl ApplicationState {
    pub fn new(database: PgPool, configuration: Configuration) -> Self {
        Self {
            database,
            configuration: Arc::new(configuration),
        }
    }
}
