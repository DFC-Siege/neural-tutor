use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use clap::Parser;
use graph_learning::{
    router::{build_administration_router, build_router},
    server::{application_state::ApplicationState, configuration::Configuration},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

pub struct TestClient {
    router: Router,
    session_cookie: Option<String>,
}

pub struct TestResponse {
    pub status: StatusCode,
    pub body: Value,
}

impl TestClient {
    pub fn new(database: PgPool, network_access: &str) -> Self {
        let state = Self::create_state(database, network_access);
        Self::with_router(build_router(state))
    }

    pub fn for_administration(database: PgPool) -> Self {
        let state = Self::create_state(database, "unrestricted");
        Self::with_router(build_administration_router(state))
    }

    fn with_router(router: Router) -> Self {
        Self {
            router,
            session_cookie: None,
        }
    }

    fn create_state(database: PgPool, network_access: &str) -> ApplicationState {
        let encryption_key = "ab".repeat(32);
        let configuration = Configuration::parse_from([
            "graph_learning",
            "--database-url=unused",
            &format!("--encryption-key={encryption_key}"),
            "--automatic-sources=disabled",
            &format!("--language-model-network-access={network_access}"),
        ]);
        ApplicationState::new(database, configuration)
    }

    pub async fn registered(database: PgPool, email: &str) -> Self {
        let mut client = Self::new(database, "unrestricted");
        let credentials = json!({ "email": email, "password": "a long password" });
        let response = client.send(Method::POST, "/api/account", credentials).await;
        assert_eq!(response.status, StatusCode::CREATED);
        client
    }

    pub async fn connect_language_model(&mut self, base_url: &str) -> String {
        let connection = json!({
            "provider": "open_ai_compatible",
            "base_url": base_url,
            "api_key": { "action": "replace", "api_key": "secret key" },
            "model_name": "test model",
        });
        let response = self
            .send(Method::POST, "/api/language-models", connection)
            .await;
        assert_eq!(response.status, StatusCode::CREATED);
        response.body["id"].as_str().unwrap().to_owned()
    }

    pub async fn get(&mut self, path: &str) -> TestResponse {
        self.send(Method::GET, path, Value::Null).await
    }

    pub async fn introduce_entropy(&mut self) -> String {
        let response = self
            .send(Method::POST, "/api/subjects", json!({ "title": "Entropy" }))
            .await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        response.body["subject_id"].as_str().unwrap().to_owned()
    }

    pub async fn send(&mut self, method: Method, path: &str, body: Value) -> TestResponse {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        self.send_request(request).await
    }

    pub async fn upload(&mut self, path: &str, data: &'static [u8]) -> TestResponse {
        let request = Request::post(path).body(Body::from(data)).unwrap();
        self.send_request(request).await
    }

    pub async fn call_mcp(&mut self, token: &str, message: Value) -> TestResponse {
        let request = Request::post("/mcp")
            .header(header::HOST, "localhost")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::ACCEPT, "application/json, text/event-stream")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::from(message.to_string()))
            .unwrap();
        self.send_request(request).await
    }

    async fn send_request(&mut self, mut request: Request<Body>) -> TestResponse {
        if let Some(cookie) = &self.session_cookie {
            let cookie = cookie.parse().unwrap();
            request.headers_mut().insert(header::COOKIE, cookie);
        }
        let response = self.router.clone().oneshot(request).await.unwrap();

        if let Some(cookie) = response.headers().get(header::SET_COOKIE) {
            let cookie = cookie.to_str().unwrap().split(';').next().unwrap();
            self.session_cookie = Some(cookie.to_owned());
        }
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        TestResponse {
            status,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        }
    }
}
