use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use clap::Parser;
use graph_learning::{
    router::build_router,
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
        let encryption_key = "ab".repeat(32);
        let configuration = Configuration::parse_from([
            "graph_learning",
            "--database-url=unused",
            &format!("--encryption-key={encryption_key}"),
            &format!("--language-model-network-access={network_access}"),
        ]);
        Self {
            router: build_router(ApplicationState::new(database, configuration)),
            session_cookie: None,
        }
    }

    pub async fn registered(database: PgPool, email: &str) -> Self {
        let mut client = Self::new(database, "unrestricted");
        let credentials = json!({ "email": email, "password": "a long password" });
        let response = client.send(Method::POST, "/api/account", credentials).await;
        assert_eq!(response.status, StatusCode::CREATED);
        client
    }

    pub async fn connect_language_model(&mut self, base_url: &str) {
        let connection = json!({
            "provider": "open_ai_compatible",
            "base_url": base_url,
            "api_key": { "action": "replace", "api_key": "secret key" },
            "model_name": "test model",
        });
        let response = self
            .send(Method::PUT, "/api/language-model-connection", connection)
            .await;
        assert_eq!(response.status, StatusCode::NO_CONTENT);
    }

    pub async fn get(&mut self, path: &str) -> TestResponse {
        self.send(Method::GET, path, Value::Null).await
    }

    pub async fn send(&mut self, method: Method, path: &str, body: Value) -> TestResponse {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(cookie) = &self.session_cookie {
            request = request.header(header::COOKIE, cookie);
        }
        let request = request.body(Body::from(body.to_string())).unwrap();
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
