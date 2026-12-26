use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{fake_language_model::FakeLanguageModel, test_client::TestClient};

#[sqlx::test]
async fn api_key_is_never_returned_or_stored_as_plaintext(database: PgPool) {
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    assert_eq!(
        client.get("/api/language-model-connection").await.body,
        Value::Null
    );

    client.connect_language_model("http://localhost:1/v1").await;
    let response = client.get("/api/language-model-connection").await;
    assert_eq!(
        response.body,
        json!({
            "provider": "open_ai_compatible",
            "base_url": "http://localhost:1/v1",
            "model_name": "test model",
            "api_key_status": "saved",
        })
    );

    let stored = sqlx::query_scalar!("SELECT encrypted_connection FROM language_model_connections")
        .fetch_one(&database)
        .await
        .unwrap();
    assert!(!String::from_utf8_lossy(&stored).contains("secret key"));
}

#[sqlx::test]
async fn learning_requires_a_language_model(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    let response = client
        .send(Method::POST, "/api/subjects", json!({ "title": "Entropy" }))
        .await;
    assert_eq!(response.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn unusable_answer_saves_nothing(database: PgPool) {
    let language_model = FakeLanguageModel::answering("not json".to_owned()).await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;

    let response = client
        .send(Method::POST, "/api/subjects", json!({ "title": "Entropy" }))
        .await;
    assert_eq!(response.status, StatusCode::BAD_GATEWAY);
    let overview = client.get("/api/knowledge-overview").await;
    assert_eq!(overview.body["subjects"], json!([]));
}

#[sqlx::test]
async fn public_only_server_does_not_contact_private_hosts(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let base_url = language_model.base_url.replace("127.0.0.1", "localhost");
    let mut client = TestClient::new(database, "public-only");
    let credentials = json!({ "email": "learner@example.com", "password": "a long password" });
    client.send(Method::POST, "/api/account", credentials).await;
    client.connect_language_model(&base_url).await;

    let response = client
        .send(Method::POST, "/api/subjects", json!({ "title": "Entropy" }))
        .await;
    assert_eq!(response.status, StatusCode::BAD_GATEWAY);
    assert!(language_model.received_requests().is_empty());
}

#[sqlx::test]
async fn changing_the_model_can_keep_the_api_key(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client.connect_language_model("http://localhost:1/v1").await;

    for (action, expected_status) in [("keep", "saved"), ("remove", "absent")] {
        let connection = json!({
            "provider": "open_ai_compatible",
            "base_url": "http://localhost:1/v1",
            "api_key": { "action": action },
            "model_name": "other model",
        });
        client
            .send(Method::PUT, "/api/language-model-connection", connection)
            .await;
        let response = client.get("/api/language-model-connection").await;
        assert_eq!(response.body["api_key_status"], expected_status);
        assert_eq!(response.body["model_name"], "other model");
    }
}

#[sqlx::test]
async fn saved_api_key_is_not_reused_for_another_address(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client.connect_language_model("http://localhost:1/v1").await;
    let connection = json!({
        "provider": "open_ai_compatible",
        "base_url": "http://localhost:2/v1",
        "api_key": { "action": "keep" },
        "model_name": "test model",
    });
    let response = client
        .send(Method::PUT, "/api/language-model-connection", connection)
        .await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    let saved = client.get("/api/language-model-connection").await;
    assert_eq!(saved.body["base_url"], "http://localhost:1/v1");
}

#[sqlx::test]
async fn incomplete_connections_are_rejected(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    let keep = json!({ "action": "keep" });
    let remove = json!({ "action": "remove" });
    for connection in [
        json!({ "provider": "anthropic", "api_key": keep, "model_name": "model" }),
        json!({
            "provider": "open_ai_compatible",
            "base_url": "http://localhost:1/v1",
            "api_key": remove,
            "model_name": " ",
        }),
        json!({
            "provider": "open_ai_compatible",
            "base_url": "file:///etc/passwd",
            "api_key": remove,
            "model_name": "model",
        }),
    ] {
        let response = client
            .send(Method::PUT, "/api/language-model-connection", connection)
            .await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[sqlx::test]
async fn ollama_answers_without_thinking_first(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    let connection = json!({
        "provider": "ollama",
        "base_url": language_model.base_url,
        "model_name": "test model",
    });
    client
        .send(Method::PUT, "/api/language-model-connection", connection)
        .await;

    let response = client
        .send(Method::POST, "/api/subjects", json!({ "title": "Entropy" }))
        .await;
    assert_eq!(response.status, StatusCode::OK);
    let requests = language_model.received_requests();
    assert_eq!(requests[0]["reasoning_effort"], "none");
}
