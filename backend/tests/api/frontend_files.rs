use std::{fs, path::PathBuf};

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
    response::Response,
};
use http_body_util::BodyExt;
use neural_tutor::server::frontend_files::serve_frontend;
use tower::ServiceExt;
use uuid::Uuid;

struct FrontendDirectory(PathBuf);

impl FrontendDirectory {
    fn create() -> Self {
        let directory = std::env::temp_dir().join(Uuid::now_v7().to_string());
        fs::create_dir_all(directory.join("assets")).unwrap();
        fs::write(directory.join("index.html"), "the page").unwrap();
        fs::write(directory.join("assets/index-1a2b.js"), "the script").unwrap();
        Self(directory)
    }

    async fn request(&self, request: Request<Body>) -> Response {
        serve_frontend(&self.0).oneshot(request).await.unwrap()
    }
}

impl Drop for FrontendDirectory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

async fn read_body(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[tokio::test]
async fn pages_are_never_reused_without_asking() {
    let directory = FrontendDirectory::create();
    for path in ["/", "/subjects/unknown"] {
        let request = Request::get(path)
            .header(header::IF_NONE_MATCH, "*")
            .header(header::IF_MODIFIED_SINCE, "Fri, 01 Jan 2100 00:00:00 GMT")
            .body(Body::empty())
            .unwrap();
        let response = directory.request(request).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-cache");
        assert!(!response.headers().contains_key(header::LAST_MODIFIED));
        assert!(!response.headers().contains_key(header::ETAG));
        assert_eq!(read_body(response).await, "the page");
    }
}

#[tokio::test]
async fn versioned_files_are_kept_and_missing_ones_are_not_found() {
    let directory = FrontendDirectory::create();
    let request = Request::get("/assets/index-1a2b.js").body(Body::empty());
    let response = directory.request(request.unwrap()).await;
    let cache_control = response.headers()[header::CACHE_CONTROL].to_str().unwrap();
    assert!(cache_control.contains("immutable"));
    assert_eq!(read_body(response).await, "the script");

    let request = Request::get("/assets/index-old.js").body(Body::empty());
    let response = directory.request(request.unwrap()).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-cache");
}
