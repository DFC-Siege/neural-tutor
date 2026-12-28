use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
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

#[sqlx::test]
async fn a_character_and_a_word_that_look_the_same_both_get_a_card(database: PgPool) {
    let create_card = |category: &str, back: &str| {
        json!({
            "language_code": "ja-JP",
            "category": category,
            "front": "は",
            "back": back,
            "pronunciation": "",
            "example": "",
            "example_translation": "",
        })
    };
    let mut first_lesson = entropy_lesson();
    first_lesson["practice_cards"] = json!([create_card("Characters", "topic marker")]);
    let mut second_lesson = entropy_lesson();
    second_lesson["practice_cards"] = json!([
        create_card("Characters", "ha"),
        create_card("Words", "Topic marker"),
    ]);
    let answers = [first_lesson, second_lesson].map(|lesson| lesson.to_string());
    let language_model = FakeLanguageModel::answering_in_turn(answers.to_vec()).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_id = client.introduce_entropy().await;
    sqlx::query("UPDATE practice_cards SET fingerprint = 'made by an older version'")
        .execute(&database)
        .await
        .unwrap();
    let path = format!("/api/subjects/{subject_id}/inquiries");
    let question = json!({ "question": "Which characters are there?" });
    let response = client.send(Method::POST, &path, question).await;
    assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);

    let cards = client.get("/api/practice-cards").await.body;
    let mut backs: Vec<&str> = cards
        .as_array()
        .unwrap()
        .iter()
        .map(|card| card["back"].as_str().unwrap())
        .collect();
    backs.sort();
    assert_eq!(backs, ["ha", "topic marker"]);
}

#[sqlx::test]
async fn cards_are_sorted_into_groups_and_the_choice_is_remembered(database: PgPool) {
    let cards: Vec<Value> = [("か", "ka"), ("き", "ki"), ("あ", "a")]
        .map(|(front, back)| {
            json!({
                "language_code": "ja-JP",
                "category": "Characters",
                "front": front,
                "back": back,
                "pronunciation": "",
                "example": "",
                "example_translation": "",
            })
        })
        .to_vec();
    let mut lesson = entropy_lesson();
    lesson["practice_cards"] = json!(cards);
    let groups = json!({ "cards": [
        { "number": 1, "category": "Characters>K-row" },
        { "number": 2, "category": "Characters > K-row" },
        { "number": 3, "category": "Characters" },
        { "number": 9, "category": "Characters > Vowels" },
    ]});
    let answers = [lesson, groups].map(|answer| answer.to_string());
    let language_model = FakeLanguageModel::answering_in_turn(answers.to_vec()).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_path = format!("/api/subjects/{}", client.introduce_entropy().await);
    let groups_path = format!("{subject_path}/practice-card-groups");
    let choice_path = format!("{subject_path}/practice-choice");

    let mut stranger = TestClient::registered(database, "stranger@example.com").await;
    let response = stranger.send(Method::POST, &groups_path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
    let response = client.send(Method::POST, &groups_path, json!(null)).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT, "{}", response.body);
    let cards = client.get("/api/practice-cards").await.body;
    let categories: Vec<&Value> = cards
        .as_array()
        .unwrap()
        .iter()
        .map(|card| &card["category"])
        .collect();
    assert_eq!(
        categories,
        ["Characters > K-row", "Characters > K-row", "Characters"]
    );

    let first_choice = json!({ "way": "recognize", "categories": [] });
    assert_eq!(client.get(&choice_path).await.body, first_choice);
    let choice = json!({ "way": "type", "categories": ["Characters > K-row"] });
    client.send(Method::PUT, &choice_path, choice.clone()).await;
    stranger
        .send(Method::PUT, &choice_path, first_choice.clone())
        .await;
    assert_eq!(client.get(&choice_path).await.body, choice);
    assert_eq!(stranger.get(&choice_path).await.body, first_choice);
}
