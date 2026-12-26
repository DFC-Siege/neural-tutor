use axum::Router;
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::{
    accounts, knowledge_graph, language_models, learning,
    server::{application_error::ApplicationError, application_state::ApplicationState},
};

pub fn build_router(state: ApplicationState) -> Router {
    let frontend_directory = &state.configuration.frontend_directory;
    let frontend = ServeDir::new(frontend_directory)
        .fallback(ServeFile::new(frontend_directory.join("index.html")));

    let api = Router::new()
        .merge(accounts::routes::account_routes())
        .merge(knowledge_graph::routes::knowledge_graph_routes())
        .merge(language_models::routes::language_model_routes())
        .merge(learning::routes::learning_routes())
        .fallback(async || ApplicationError::NotFound);

    Router::new()
        .nest("/api", api)
        .fallback_service(frontend)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
