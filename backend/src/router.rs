use axum::Router;
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::{
    accounts, annotations, assessment, knowledge_graph, language_models, learning, mcp, media,
    overview,
    server::{application_error::ApplicationError, application_state::ApplicationState},
    sources, vocabulary,
};

pub fn build_router(state: ApplicationState) -> Router {
    let frontend_directory = &state.configuration.frontend_directory;
    let frontend = ServeDir::new(frontend_directory)
        .fallback(ServeFile::new(frontend_directory.join("index.html")));

    let api = Router::new()
        .merge(accounts::routes::account_routes())
        .merge(accounts::access_token_routes::access_token_routes())
        .merge(annotations::routes::annotation_routes())
        .merge(assessment::routes::assessment_routes())
        .merge(knowledge_graph::routes::knowledge_graph_routes())
        .merge(language_models::routes::language_model_routes())
        .merge(learning::routes::learning_routes())
        .merge(learning::tutor_instruction_routes::tutor_instruction_routes())
        .merge(media::routes::media_routes())
        .merge(overview::routes::overview_routes())
        .merge(sources::routes::source_routes())
        .merge(vocabulary::routes::vocabulary_routes())
        .fallback(async || ApplicationError::NotFound);

    Router::new()
        .nest("/api", api)
        .merge(mcp::routes::mcp_routes(&state))
        .fallback_service(frontend)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
