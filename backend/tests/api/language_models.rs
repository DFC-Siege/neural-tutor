use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use crate::support::{fake_language_model::FakeLanguageModel, test_client::TestClient};

#[sqlx::test]
async fn api_key_is_never_returned_or_stored_as_plaintext(database: PgPool) {
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    assert_eq!(
        client.get("/api/language-models").await.body,
        json!({
            "connections": [],
            "selected_id": null,
            "web_search_id": null,
            "lesson_review_id": null,
            "tool_building_id": null,
            "claude_code": "disabled",
            "shared_models": [],
        })
    );

    let id = client.connect_language_model("http://localhost:1/v1").await;
    let response = client.get("/api/language-models").await;
    assert_eq!(
        response.body["connections"][0],
        json!({
            "id": id,
            "name": null,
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
    client.open_registration().await;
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
    let id = client.connect_language_model("http://localhost:1/v1").await;
    let path = format!("/api/language-models/{id}");

    for (action, expected_status) in [("keep", "saved"), ("remove", "absent")] {
        let connection = json!({
            "provider": "open_ai_compatible",
            "base_url": "http://localhost:1/v1",
            "api_key": { "action": action },
            "model_name": "other model",
        });
        client.send(Method::PUT, &path, connection).await;
        let response = client.get("/api/language-models").await;
        let connection = &response.body["connections"][0];
        assert_eq!(connection["api_key_status"], expected_status);
        assert_eq!(connection["model_name"], "other model");
    }
}

#[sqlx::test]
async fn a_model_can_have_a_name(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    let id = client.connect_language_model("http://localhost:1/v1").await;
    let path = format!("/api/language-models/{id}");
    let long_name = "n".repeat(61);
    for (name, expected_status, expected_name) in [
        (
            " Patient teacher ",
            StatusCode::NO_CONTENT,
            json!("Patient teacher"),
        ),
        (
            &long_name,
            StatusCode::UNPROCESSABLE_ENTITY,
            json!("Patient teacher"),
        ),
        (" ", StatusCode::NO_CONTENT, json!(null)),
    ] {
        let model = json!({
            "name": name,
            "provider": "open_ai_compatible",
            "base_url": "http://localhost:1/v1",
            "api_key": { "action": "keep" },
            "model_name": "test model",
        });
        let response = client.send(Method::PUT, &path, model).await;
        assert_eq!(response.status, expected_status);
        let models = client.get("/api/language-models").await.body;
        assert_eq!(models["connections"][0]["name"], expected_name);
    }
}

#[sqlx::test]
async fn saved_api_key_is_not_reused_for_another_address(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    let id = client.connect_language_model("http://localhost:1/v1").await;
    let connection = json!({
        "provider": "open_ai_compatible",
        "base_url": "http://localhost:2/v1",
        "api_key": { "action": "keep" },
        "model_name": "test model",
    });
    let path = format!("/api/language-models/{id}");
    let response = client.send(Method::PUT, &path, connection).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    let saved = client.get("/api/language-models").await;
    assert_eq!(
        saved.body["connections"][0]["base_url"],
        "http://localhost:1/v1"
    );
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
            .send(Method::POST, "/api/language-models", connection)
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
        .send(Method::POST, "/api/language-models", connection)
        .await;

    let response = client
        .send(Method::POST, "/api/subjects", json!({ "title": "Entropy" }))
        .await;
    assert_eq!(response.status, StatusCode::OK);
    let requests = language_model.received_requests();
    assert_eq!(requests[0]["reasoning_effort"], "none");
}

#[sqlx::test]
async fn questions_go_to_the_selected_model(database: PgPool) {
    let first_model = FakeLanguageModel::teaching_entropy().await;
    let second_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    let first_id = client.connect_language_model(&first_model.base_url).await;
    let second_id = client.connect_language_model(&second_model.base_url).await;
    let models = client.get("/api/language-models").await.body;
    assert_eq!(models["selected_id"], second_id);

    let selection_path = format!("/api/language-models/{first_id}/selection");
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let response = stranger
        .send(Method::PUT, &selection_path, json!(null))
        .await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
    client.send(Method::PUT, &selection_path, json!(null)).await;
    client.introduce_entropy().await;
    assert_eq!(first_model.received_requests().len(), 1);
    assert!(second_model.received_requests().is_empty());

    let first_path = format!("/api/language-models/{first_id}");
    client.send(Method::DELETE, &first_path, json!(null)).await;
    let models = client.get("/api/language-models").await.body;
    assert_eq!(models["selected_id"], second_id);
}

#[sqlx::test]
async fn tutor_instructions_can_be_changed_and_reset(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let path = "/api/tutor-instructions";
    let default_instructions = client.get(path).await.body["instructions"].clone();

    let instructions = json!({ "instructions": "Explain like a pirate" });
    client.send(Method::PUT, path, instructions).await;
    client.introduce_entropy().await;
    let requests = language_model.received_requests();
    let sent_instructions = requests[0]["messages"][0]["content"].as_str().unwrap();
    assert!(sent_instructions.starts_with("Explain like a pirate"));

    client.send(Method::DELETE, path, json!(null)).await;
    let instructions = client.get(path).await.body["instructions"].clone();
    assert_eq!(instructions, default_instructions);
}

#[sqlx::test]
async fn claude_code_is_only_used_when_the_server_allows_it(database: PgPool) {
    let mut client = TestClient::registered(database, "learner@example.com").await;
    let connection = json!({ "provider": "claude_code", "model_name": "haiku" });
    client
        .send(Method::POST, "/api/language-models", connection)
        .await;
    let request = json!({ "title": "Entropy" });
    let response = client.send(Method::POST, "/api/subjects", request).await;
    assert_eq!(response.status, StatusCode::BAD_GATEWAY);
    assert!(response.body.to_string().contains("turned off"));
}
