use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use crate::support::{fake_language_model::FakeLanguageModel, test_client::TestClient};

#[sqlx::test]
async fn graphs_are_private_to_their_user(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut owner = TestClient::registered(database.clone(), "owner@example.com").await;
    owner.connect_language_model(&language_model.base_url).await;
    let introduction = json!({ "title": "Entropy" });
    let response = owner
        .send(Method::POST, "/api/subjects", introduction)
        .await;
    let subject_path = format!(
        "/api/subjects/{}",
        response.body["subject_id"].as_str().unwrap()
    );

    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    stranger
        .connect_language_model(&language_model.base_url)
        .await;
    let question = json!({ "question": "Why?" });
    let inquiries_path = format!("{subject_path}/inquiries");
    for response in [
        stranger.get(&subject_path).await,
        stranger
            .send(Method::DELETE, &subject_path, json!(null))
            .await,
        stranger.send(Method::POST, &inquiries_path, question).await,
    ] {
        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }
    let overview = stranger.get("/api/knowledge-overview").await;
    assert_eq!(overview.body["subjects"], json!([]));
    assert_eq!(owner.get(&subject_path).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn visitors_cannot_use_the_api(database: PgPool) {
    let mut visitor = TestClient::new(database, "unrestricted");
    for path in [
        "/api/knowledge-overview",
        "/api/language-model-connection",
        "/api/account",
    ] {
        assert_eq!(visitor.get(path).await.status, StatusCode::UNAUTHORIZED);
    }
}
