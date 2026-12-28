use std::path::Path;

use axum::{Router, middleware::from_fn_with_state};
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::{
    accounts::{self, authenticated_user::open_session},
    administration, annotations, assessment, custom_tools, language_models, learning,
    lesson_review, mcp, media, overview, practice, search,
    server::{application_error::ApplicationError, application_state::ApplicationState},
    sources, speech,
};

pub fn build_router(state: ApplicationState) -> Router {
    let api = Router::new()
        .merge(accounts::routes::account_routes())
        .merge(accounts::password_routes::password_routes())
        .merge(accounts::access_token::routes::access_token_routes())
        .merge(annotations::routes::annotation_routes())
        .merge(assessment::routes::assessment_routes())
        .merge(custom_tools::routes::custom_tool_routes())
        .merge(language_models::routes::language_model_routes())
        .merge(learning::routes::learning_routes())
        .merge(learning::plan::routes::learning_plan_routes())
        .merge(learning::related_subjects::routes::related_subject_routes())
        .merge(learning::tutor_instructions::routes::tutor_instruction_routes())
        .merge(lesson_review::routes::lesson_review_routes())
        .merge(media::routes::media_routes())
        .merge(overview::routes::overview_routes())
        .merge(sources::routes::source_routes())
        .merge(search::routes::search_routes())
        .merge(speech::routes::speech_routes())
        .merge(practice::routes::practice_routes())
        .fallback(async || ApplicationError::NotFound)
        .layer(from_fn_with_state(state.clone(), open_session));

    let frontend = serve_frontend(&state.configuration.frontend_directory);
    Router::new()
        .nest("/api", api)
        .merge(mcp::routes::mcp_routes(&state))
        .fallback_service(frontend)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

pub fn build_administration_router(state: ApplicationState) -> Router {
    let api = Router::new()
        .merge(administration::routes::administration_routes())
        .merge(administration::session_routes::administrator_session_routes())
        .merge(administration::shared_model_routes::shared_model_routes())
        .merge(administration::tool_routes::tool_administration_routes())
        .fallback(async || ApplicationError::NotFound);

    let frontend = serve_frontend(&state.configuration.administration_frontend_directory);
    Router::new()
        .nest("/api", api)
        .fallback_service(frontend)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

fn serve_frontend(directory: &Path) -> ServeDir<ServeFile> {
    ServeDir::new(directory).fallback(ServeFile::new(directory.join("index.html")))
}
