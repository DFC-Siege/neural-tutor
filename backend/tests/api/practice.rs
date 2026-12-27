use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

#[sqlx::test]
async fn practice_cards_of_a_lesson_can_be_reviewed(database: PgPool) {
    let mut lesson = entropy_lesson();
    lesson["practice_cards"] = json!([{
        "language_code": "es-ES",
        "category": "Words",
        "front": "la casa",
        "back": "the house",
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

    let cards = client.get("/api/practice-cards").await.body;
    assert_eq!(cards[0]["front"], "la casa");
    assert_eq!(cards[0]["level"], "unfamiliar");
    let card_path = format!("/api/practice-cards/{}", cards[0]["id"].as_str().unwrap());
    let review_path = format!("{card_path}/reviews");
    let review = json!({ "recall": "remembered" });

    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let response = stranger
        .send(Method::POST, &review_path, review.clone())
        .await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
    client.send(Method::POST, &review_path, review).await;
    let reviewed_cards = client.get("/api/practice-cards").await.body;
    assert_eq!(reviewed_cards[0]["level"], "learning");
    assert_ne!(
        reviewed_cards[0]["next_review_at"],
        cards[0]["next_review_at"]
    );

    client.send(Method::DELETE, &card_path, json!(null)).await;
    assert_eq!(client.get("/api/practice-cards").await.body, json!([]));
}
