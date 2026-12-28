use axum::http::Method;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

async fn search(client: &mut TestClient, text: &str) -> Value {
    let request = json!({ "text": text });
    client.send(Method::POST, "/api/search", request).await.body
}

#[sqlx::test]
async fn lessons_are_found_despite_typing_mistakes(database: PgPool) {
    let mut lesson = entropy_lesson();
    lesson["explanation"] =
        json!("## Beginning\n\nA messy room is likely.\n\nPedir un café, or 水をください.");
    let language_model = FakeLanguageModel::answering(lesson.to_string()).await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_id = client.introduce_entropy().await;
    client.open_suggestion(&subject_id).await;
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;

    for (text, excerpt) in [
        ("entorpy", "Beginning"),
        ("messy romo", "A messy room is likely."),
        ("CAFE", "Pedir un café, or 水をください."),
        ("水", "Pedir un café, or 水をください."),
    ] {
        let results = search(&mut client, text).await;
        assert_eq!(results["lessons"][0]["excerpt"], excerpt, "{text}");
        assert_eq!(
            search(&mut stranger, text).await,
            json!({ "subjects": [], "lessons": [] })
        );
    }
    let results = search(&mut client, "probabilty").await;
    assert_eq!(results["subjects"][0]["title"], "Probability");
    for text in ["", "volcano", "messy volcano"] {
        let results = search(&mut client, text).await;
        assert_eq!(results["lessons"], json!([]), "{text}");
    }
}
