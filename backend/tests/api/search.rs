use serde_json::json;
use sqlx::PgPool;

use crate::support::{
    fake_language_model::{FakeLanguageModel, entropy_lesson},
    test_client::TestClient,
};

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
    client.introduce_entropy().await;
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;

    for (text, excerpt) in [
        ("entorpy", "Beginning"),
        ("messy%20romo", "A messy room is likely."),
        ("CAFE", "Pedir un café, or 水をください."),
        ("%E6%B0%B4", "Pedir un café, or 水をください."),
    ] {
        let path = format!("/api/search?text={text}");
        let results = client.get(&path).await.body;
        assert_eq!(results["lessons"][0]["excerpt"], excerpt, "{text}");
        assert_eq!(
            stranger.get(&path).await.body,
            json!({ "subjects": [], "lessons": [] })
        );
    }
    let results = client.get("/api/search?text=probabilty").await.body;
    assert_eq!(results["subjects"][0]["title"], "Probability");
    for text in ["", "volcano", "messy%20volcano"] {
        let results = client.get(&format!("/api/search?text={text}")).await.body;
        assert_eq!(results["lessons"], json!([]), "{text}");
    }
}
