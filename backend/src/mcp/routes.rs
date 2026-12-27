use std::sync::Arc;

use axum::{
    Router,
    extract::{Request, State},
    http::header,
    middleware::{Next, from_fn_with_state},
    response::Response,
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
};

use super::tools::LearningTools;
use crate::{
    accounts::access_token::{AccessToken, find_content_key_by_access_token},
    server::{
        application_error::{ApplicationError, ApplicationResult},
        application_state::ApplicationState,
    },
};

pub fn mcp_routes(state: &ApplicationState) -> Router<ApplicationState> {
    let tools = LearningTools::new(state.clone());
    let configuration = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .disable_allowed_hosts();
    let service = StreamableHttpService::new(
        move || Ok(tools.clone()),
        Arc::new(NeverSessionManager::default()),
        configuration,
    );
    Router::new()
        .route_service("/mcp", service)
        .layer(from_fn_with_state(state.clone(), require_access_token))
}

async fn require_access_token(
    State(state): State<ApplicationState>,
    mut request: Request,
    next: Next,
) -> ApplicationResult<Response> {
    let token = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(AccessToken::from_header_value)
        .ok_or(ApplicationError::NotLoggedIn)?;
    let key = find_content_key_by_access_token(&state.database, &token)
        .await?
        .ok_or(ApplicationError::NotLoggedIn)?;
    state.unlocked_content.remember(key.clone());
    request.extensions_mut().insert(key);
    Ok(next.run(request).await)
}
