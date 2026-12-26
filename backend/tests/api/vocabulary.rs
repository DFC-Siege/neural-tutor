use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

#[sqlx::test]
async fn lesson_words_can_be_practiced(database: PgPool) {
    let mut lesson = entropy_lesson();
    lesson["vocabulary"] = json!([{
        "language_code": "es-ES",
        "term": "la casa",
        "translation": "the house",
        "pronunciation": "la KA-sa",
        "example": "La casa es grande.",
        "example_translation": "The house is big.",
    }]);
    let language_model = FakeLanguageModel::answering(lesson.to_string()).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    client.introduce_entropy().await;

    let words = client.get("/api/vocabulary").await.body;
    assert_eq!(words[0]["term"], "la casa");
    assert_eq!(words[0]["level"], "unfamiliar");
    let word_path = format!("/api/vocabulary/{}", words[0]["id"].as_str().unwrap());
    let review_path = format!("{word_path}/reviews");
    let review = json!({ "recall": "remembered" });

    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let response = stranger
        .send(Method::POST, &review_path, review.clone())
        .await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
    client.send(Method::POST, &review_path, review).await;
    let reviewed_words = client.get("/api/vocabulary").await.body;
    assert_eq!(reviewed_words[0]["level"], "learning");
    assert_ne!(
        reviewed_words[0]["next_review_at"],
        words[0]["next_review_at"]
    );

    client.send(Method::DELETE, &word_path, json!(null)).await;
    assert_eq!(client.get("/api/vocabulary").await.body, json!([]));
}

#[sqlx::test]
async fn language_subjects_get_a_practical_language_lesson(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database, "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    for title in ["Entropy", "Spanish greetings"] {
        client
            .send(Method::POST, "/api/subjects", json!({ "title": title }))
            .await;
    }

    let requests = language_model.received_requests();
    let is_language_lesson: Vec<bool> = requests
        .iter()
        .map(|request| request.to_string().contains("practical language lesson"))
        .collect();
    assert_eq!(is_language_lesson, [false, true]);
}
