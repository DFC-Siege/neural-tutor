use std::path::Path;

use axum::{
    Router,
    extract::Request,
    http::{HeaderValue, header},
    middleware::{Next, from_fn},
    response::Response,
};
use tower_http::services::{ServeDir, ServeFile};

const KEEP_FOR_A_YEAR: HeaderValue =
    HeaderValue::from_static("public, max-age=31536000, immutable");
const ASK_EVERY_TIME: HeaderValue = HeaderValue::from_static("no-cache");

pub fn serve_frontend(directory: &Path) -> Router {
    let versioned_files = Router::new()
        .fallback_service(ServeDir::new(directory.join("assets")))
        .layer(from_fn(keep_versioned_file));
    let pages = ServeDir::new(directory).fallback(ServeFile::new(directory.join("index.html")));
    let pages = Router::new()
        .fallback_service(pages)
        .layer(from_fn(always_send_newest_file));
    Router::new()
        .nest("/assets", versioned_files)
        .fallback_service(pages)
}

async fn keep_versioned_file(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let cache_control = if response.status().is_success() {
        KEEP_FOR_A_YEAR
    } else {
        ASK_EVERY_TIME
    };
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, cache_control);
    response
}

async fn always_send_newest_file(mut request: Request, next: Next) -> Response {
    for condition in [header::IF_NONE_MATCH, header::IF_MODIFIED_SINCE] {
        request.headers_mut().remove(condition);
    }
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    for version in [header::ETAG, header::LAST_MODIFIED] {
        headers.remove(version);
    }
    headers.insert(header::CACHE_CONTROL, ASK_EVERY_TIME);
    response
}
