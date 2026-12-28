use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

#[sqlx::test]
async fn exercises_in_lessons_are_checked_and_can_be_tried_again(database: PgPool) {
    let mut lesson = entropy_lesson();
    lesson["exercises"] = json!([{
        "kind": "calculation",
        "question": "How many arrangements do two coins have?",
        "other_texts": [],
        "explanation": "2 times 2",
        "answers": ["4"],
        "unit": "",
    }]);
    let language_model = FakeLanguageModel::answering(lesson.to_string()).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_path = format!("/api/subjects/{}", client.introduce_entropy().await);
    let subject = client.get(&subject_path).await.body;
    let exercise = &subject["inquiries"][0]["exercises"][0];
    assert_eq!(exercise["exercise"]["kind"], "calculation");
    assert_eq!(exercise["exercise"]["correct_value"], json!(null));
    assert_eq!(exercise["latest_attempt"], json!(null));

    let path = format!(
        "/api/lesson-exercises/{}/attempts",
        exercise["id"].as_str().unwrap()
    );
    let attempt = |value: i32| json!({ "answer": { "kind": "calculation", "value": value } });
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let refusal = stranger.send(Method::POST, &path, attempt(4)).await;
    assert_eq!(refusal.status, StatusCode::NOT_FOUND);
    let wrong_kind = json!({ "answer": { "kind": "open", "answer": "four" } });
    let refusal = client.send(Method::POST, &path, wrong_kind).await;
    assert_eq!(refusal.status, StatusCode::UNPROCESSABLE_ENTITY);
    for (value, verdict) in [(3, "incorrect"), (4, "correct")] {
        let grade = client.send(Method::POST, &path, attempt(value)).await.body;
        assert_eq!(grade["verdict"], verdict);
    }

    let subject = client.get(&subject_path).await.body;
    let latest_attempt = &subject["inquiries"][0]["exercises"][0]["latest_attempt"];
    assert_eq!(latest_attempt["grade"]["verdict"], "correct");
    assert_eq!(latest_attempt["answer"]["value"], 4.0);
}
