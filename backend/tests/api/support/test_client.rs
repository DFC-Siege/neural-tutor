use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use clap::Parser;
use http_body_util::BodyExt;
use neural_tutor::{
    router::{build_administration_router, build_router},
    server::{application_state::ApplicationState, configuration::Configuration},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

pub struct TestClient {
    pub state: ApplicationState,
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
        Self::with_router(state.clone(), build_router(state))
    }

    pub async fn hearing_speech(database: PgPool, speech_url: &str) -> Self {
        let mut configuration = Self::create_configuration("unrestricted");
        configuration.speech_url = Some(speech_url.parse().unwrap());
        let state = ApplicationState::new(database, configuration);
        let mut client = Self::with_router(state.clone(), build_router(state));
        client.register("listener@example.com").await;
        client
    }

    pub fn for_administration(database: PgPool) -> Self {
        let state = Self::create_state(database, "unrestricted");
        Self::with_router(state.clone(), build_administration_router(state))
    }

    fn with_router(state: ApplicationState, router: Router) -> Self {
        Self {
            state,
            router,
            session_cookie: None,
        }
    }

    fn create_state(database: PgPool, network_access: &str) -> ApplicationState {
        ApplicationState::new(database, Self::create_configuration(network_access))
    }

    fn create_configuration(network_access: &str) -> Configuration {
        let encryption_key = "ab".repeat(32);
        Configuration::parse_from([
            "neural_tutor",
            "--database-url=unused",
            &format!("--encryption-key={encryption_key}"),
            "--automatic-sources=disabled",
            &format!("--language-model-network-access={network_access}"),
        ])
    }

    pub async fn registered(database: PgPool, email: &str) -> Self {
        let mut client = Self::new(database, "unrestricted");
        client.register(email).await;
        client
    }

    async fn register(&mut self, email: &str) {
        let credentials = json!({ "email": email, "password": "a long password" });
        let response = self.send(Method::POST, "/api/account", credentials).await;
        assert_eq!(response.status, StatusCode::CREATED);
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
