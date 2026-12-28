use axum::http::{Method, StatusCode};
use neural_tutor::lesson_review::reviewer::{ReviewProgress, review_next_lesson};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

async fn learn_with_review(database: &PgPool, review: Value) -> (TestClient, FakeLanguageModel) {
    let answers = vec![entropy_lesson().to_string(), review.to_string()];
    let language_model = FakeLanguageModel::answering_in_turn(answers).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    let connection_id = client
        .connect_language_model(&language_model.base_url)
        .await;
    client.introduce_entropy().await;
    let state = client.state.clone();
    let progress = review_next_lesson(&state).await.unwrap();
    assert_eq!(progress, ReviewProgress::NothingToReview);

    let path = format!("/api/language-models/{connection_id}/purposes/lesson_review");
    let response = client.send(Method::PUT, &path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    for progress in [
        ReviewProgress::LessonReviewed,
        ReviewProgress::NothingToReview,
    ] {
        assert_eq!(review_next_lesson(&state).await.unwrap(), progress);
    }
    (client, language_model)
}

#[sqlx::test]
async fn a_mistake_is_corrected_once_and_can_be_put_back(database: PgPool) {
    let mistake = json!({
        "quote": "possible arrangements",
        "replacement": "microscopic arrangements",
        "reason": "It is about the microscopic ones.",
    });
    let review = json!({ "mistakes": [mistake] });
    let (mut client, _language_model) = learn_with_review(&database, review).await;
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;

    let corrections = client.get("/api/lesson-corrections").await.body;
    let correction = &corrections[0];
    assert_eq!(correction["corrected_mistakes"], json!([mistake]));
    assert_eq!(correction["is_seen"], false);
    assert_eq!(
        stranger.get("/api/lesson-corrections").await.body,
        json!([])
    );
    let subject_path = format!(
        "/api/subjects/{}",
        correction["subject_id"].as_str().unwrap()
    );
    let subject = client.get(&subject_path).await.body;
    assert_eq!(
        subject["inquiries"][0]["explanation"],
        "Entropy counts the microscopic arrangements."
    );

    let path = format!(
        "/api/lesson-corrections/{}",
        correction["inquiry_id"].as_str().unwrap()
    );
    let refusal = stranger.send(Method::DELETE, &path, json!(null)).await;
    assert_eq!(refusal.status, StatusCode::NOT_FOUND);
    let seen_path = format!("{path}/seen");
    client.send(Method::PUT, &seen_path, json!(null)).await;
    let corrections = client.get("/api/lesson-corrections").await.body;
    assert_eq!(corrections[0]["is_seen"], true);

    let response = client.send(Method::DELETE, &path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let subject = client.get(&subject_path).await.body;
    assert_eq!(
        subject["inquiries"][0]["explanation"],
        entropy_lesson()["explanation"]
    );
    assert_eq!(client.get("/api/lesson-corrections").await.body, json!([]));
}

#[sqlx::test]
async fn lessons_without_mistakes_and_failed_reviews_stay_unchanged(database: PgPool) {
    let (mut client, language_model) = learn_with_review(&database, json!("no review")).await;
    assert_eq!(client.get("/api/lesson-corrections").await.body, json!([]));
    let request_count = language_model.received_requests().len();
    let state = client.state.clone();
    sqlx::query("UPDATE lesson_reviews SET reviewed_at = now() - interval '2 hours'")
        .execute(&database)
        .await
        .unwrap();
    let progress = review_next_lesson(&state).await.unwrap();
    assert_eq!(progress, ReviewProgress::NothingToReview);

    let models = client.get("/api/language-models").await.body;
    let connection_id = models["selected_id"].as_str().unwrap();
    let path = format!("/api/language-models/{connection_id}/purposes/lesson_review");
    client.send(Method::PUT, &path, json!(null)).await;
    let progress = review_next_lesson(&state).await.unwrap();
    assert_eq!(progress, ReviewProgress::LessonReviewed);
    assert!(language_model.received_requests().len() > request_count);
}

#[sqlx::test]
async fn a_correction_that_is_not_confirmed_changes_nothing(database: PgPool) {
    let review = json!({ "mistakes": [{
        "reason": "This is not true.",
        "quote": "possible arrangements",
        "replacement": "impossible arrangements",
    }]});
    let (mut client, _language_model) = learn_with_review(&database, review).await;
    assert_eq!(client.get("/api/lesson-corrections").await.body, json!([]));
    let outcome: String = sqlx::query_scalar("SELECT outcome::text FROM lesson_reviews")
        .fetch_one(&database)
        .await
        .unwrap();
    assert_eq!(outcome, "no_mistakes");
}
