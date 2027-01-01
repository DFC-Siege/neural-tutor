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
    let mut found_mistake = mistake.clone();
    found_mistake["text_number"] = json!(1);
    let review = json!({ "mistakes": [found_mistake] });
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
        "text_number": 1,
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

fn lesson_with_card_and_exercise() -> Value {
    let mut lesson = entropy_lesson();
    lesson["practice_cards"] = json!([{
        "language_code": "",
        "category": "Words",
        "front": "Entropy",
        "back": "Counts the possible arrangements",
        "pronunciation": "",
        "example": "",
        "example_translation": "",
    }]);
    lesson["exercises"] = json!([{
        "kind": "open",
        "question": "What are the possible arrangements?",
        "other_texts": [],
        "explanation": "",
        "answers": ["Ways to place particles"],
        "unit": "",
    }]);
    lesson
}

fn replace_possible(text_numbers: &[usize]) -> Value {
    let mistakes: Vec<Value> = text_numbers
        .iter()
        .map(|number| {
            json!({
                "reason": "Wrong word.",
                "text_number": number,
                "quote": "possible",
                "replacement": "microscopic",
            })
        })
        .collect();
    json!({ "mistakes": mistakes })
}

async fn read_texts(client: &mut TestClient, subject_path: &str) -> [Value; 3] {
    let inquiry = client.get(subject_path).await.body["inquiries"][0].clone();
    let cards = client.get("/api/practice-cards").await.body;
    [
        inquiry["explanation"].clone(),
        cards[0]["back"].clone(),
        inquiry["exercises"][0]["exercise"]["question"].clone(),
    ]
}

#[sqlx::test]
async fn a_learner_can_have_a_lesson_with_its_card_and_exercise_checked(database: PgPool) {
    let answers = [
        lesson_with_card_and_exercise(),
        replace_possible(&[3, 4]),
        replace_possible(&[1]),
        json!({ "mistakes": [] }),
        replace_possible(&[99]),
    ];
    let answers = answers.iter().map(Value::to_string).collect();
    let language_model = FakeLanguageModel::answering_in_turn(answers).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_path = format!("/api/subjects/{}", client.introduce_entropy().await);
    let inquiry = client.get(&subject_path).await.body["inquiries"][0].clone();
    let inquiry_id = inquiry["id"].as_str().unwrap();
    let original_texts = read_texts(&mut client, &subject_path).await;
    let check_path = format!("/api/lesson-reviews/{inquiry_id}");

    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let refusal = stranger.send(Method::POST, &check_path, json!(null)).await;
    assert_eq!(refusal.status, StatusCode::NOT_FOUND);

    let response = client.send(Method::POST, &check_path, json!(null)).await;
    assert_eq!(response.body, "corrected");
    let texts = read_texts(&mut client, &subject_path).await;
    assert_eq!(texts[0], original_texts[0]);
    assert_eq!(texts[1], "Counts the microscopic arrangements");
    assert_eq!(texts[2], "What are the microscopic arrangements?");

    let response = client.send(Method::POST, &check_path, json!(null)).await;
    assert_eq!(response.body, "corrected");
    let texts = read_texts(&mut client, &subject_path).await;
    assert_eq!(texts[0], "Entropy counts the microscopic arrangements.");
    let corrections = client.get("/api/lesson-corrections").await.body;
    assert_eq!(corrections.as_array().unwrap().len(), 1);
    let mistakes = corrections[0]["corrected_mistakes"].as_array().unwrap();
    assert_eq!(mistakes.len(), 3);

    for outcome in ["no_mistakes", "failed"] {
        let response = client.send(Method::POST, &check_path, json!(null)).await;
        assert_eq!(response.body, outcome);
    }
    assert_eq!(read_texts(&mut client, &subject_path).await, texts);

    let undo_path = format!("/api/lesson-corrections/{inquiry_id}");
    let response = client.send(Method::DELETE, &undo_path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(read_texts(&mut client, &subject_path).await, original_texts);
}
