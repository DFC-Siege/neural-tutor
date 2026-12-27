use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

#[sqlx::test]
async fn only_verified_quotes_become_citations(database: PgPool) {
    let mut lesson = entropy_lesson();
    lesson["explanation"] = json!("Disorder tends to grow [1].");
    lesson["citations"] = json!([
        { "passage_number": 1, "quote": "disorder tends to grow" },
        { "passage_number": 1, "quote": "an invented quote here" },
    ]);
    let answers = [entropy_lesson(), lesson].map(|answer| answer.to_string());
    let language_model = FakeLanguageModel::answering_in_turn(answers.to_vec()).await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_path = format!("/api/subjects/{}", client.introduce_entropy().await);
    let sources_path = format!("{subject_path}/sources");

    let source = json!({
        "kind": "text",
        "title": "Lecture notes",
        "content": "In a closed system, disorder tends to grow over time.",
    });
    let response = client.send(Method::POST, &sources_path, source).await;
    assert_eq!(response.status, StatusCode::CREATED);

    let question = json!({ "question": "Why does disorder grow?" });
    let inquiries_path = format!("{subject_path}/inquiries");
    client.send(Method::POST, &inquiries_path, question).await;
    let requests = language_model.received_requests();
    let message = requests[1]["messages"][1]["content"].as_str().unwrap();
    assert!(message.contains("[1] Lecture notes: In a closed system"));

    let inquiry = client.get(&subject_path).await.body["inquiries"][1].clone();
    assert_eq!(
        inquiry["citations"],
        json!([{
            "number": 1,
            "quote": "disorder tends to grow",
            "source_title": "Lecture notes",
            "source_origin": { "kind": "text" },
        }])
    );

    let sources = client.get(&sources_path).await.body;
    let source_path = format!("{sources_path}/{}", sources[0]["id"].as_str().unwrap());
    client.send(Method::DELETE, &source_path, json!(null)).await;
    assert_eq!(client.get(&sources_path).await.body, json!([]));
}

#[sqlx::test]
async fn private_pages_and_foreign_subjects_are_rejected(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let sources_path = format!("/api/subjects/{}/sources", client.introduce_entropy().await);
    for url in ["http://127.0.0.1:3000/", "file:///etc/passwd", "entropy"] {
        let source = json!({ "kind": "webpage", "url": url });
        let response = client.send(Method::POST, &sources_path, source).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let source = json!({ "kind": "text", "title": "Notes", "content": "Text" });
    let response = stranger.send(Method::POST, &sources_path, source).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn found_private_pages_are_never_read(database: PgPool) {
    let search_answer = json!({ "urls": ["http://127.0.0.1:3000/", "not an address"] });
    let answers = [entropy_lesson(), search_answer].map(|answer| answer.to_string());
    let language_model = FakeLanguageModel::answering_in_turn(answers.to_vec()).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_path = format!("/api/subjects/{}", client.introduce_entropy().await);
    let models = client.get("/api/language-models").await.body;
    let model_path = format!(
        "/api/language-models/{}/purposes/web_search",
        models["selected_id"].as_str().unwrap()
    );
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let response = stranger.send(Method::PUT, &model_path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
    client.send(Method::PUT, &model_path, json!(null)).await;

    let search_path = format!("{subject_path}/source-searches");
    let request = json!({ "purpose": "practice_test" });
    let response = client.send(Method::POST, &search_path, request).await;
    assert_eq!(response.body, json!({ "found_count": 0 }));
    let requests = language_model.received_requests();
    assert!(requests[1].to_string().contains("practice tests"));

    client
        .send(
            Method::DELETE,
            "/api/language-model-purposes/web_search",
            json!(null),
        )
        .await;
    let models = client.get("/api/language-models").await.body;
    assert_eq!(models["web_search_id"], json!(null));
}
