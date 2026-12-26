use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use crate::support::{fake_language_model::FakeLanguageModel, test_client::TestClient};

#[sqlx::test]
async fn notes_and_bookmarks_are_private(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_path = format!("/api/subjects/{}", client.introduce_entropy().await);
    let subject = client.get(&subject_path).await.body;
    let inquiry_id = subject["inquiries"][0]["id"].as_str().unwrap();
    let bookmark_path = format!("/api/inquiries/{inquiry_id}/bookmark");
    let notes_path = format!("{subject_path}/notes");
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;

    let first_note = json!({ "content": "Think of a messy room" });
    let changed_note = json!({ "content": "Think of cards" });
    let response = client
        .send(Method::POST, &notes_path, first_note.clone())
        .await;
    assert_eq!(response.status, StatusCode::CREATED);
    let notes = client.get(&notes_path).await.body;
    let note_path = format!("/api/notes/{}", notes[0]["id"].as_str().unwrap());
    client
        .send(Method::PUT, &note_path, changed_note.clone())
        .await;
    for (method, path) in [(Method::POST, &notes_path), (Method::PUT, &note_path)] {
        let response = stranger.send(method, path, first_note.clone()).await;
        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }
    stranger.send(Method::DELETE, &note_path, json!(null)).await;
    let notes = client.get(&notes_path).await.body;
    assert_eq!(notes[0]["content"], "Think of cards");

    client.send(Method::PUT, &bookmark_path, json!(null)).await;
    client.send(Method::PUT, &bookmark_path, json!(null)).await;
    stranger
        .send(Method::PUT, &bookmark_path, json!(null))
        .await;
    stranger
        .send(Method::DELETE, &bookmark_path, json!(null))
        .await;
    assert_eq!(stranger.get("/api/bookmarks").await.body, json!([]));
    let bookmarks = client.get("/api/bookmarks").await.body;
    assert_eq!(bookmarks.as_array().unwrap().len(), 1);
    assert_eq!(bookmarks[0]["inquiry_id"], inquiry_id);
    assert_eq!(bookmarks[0]["subject_id"], subject["id"]);

    client
        .send(Method::DELETE, &bookmark_path, json!(null))
        .await;
    assert_eq!(client.get("/api/bookmarks").await.body, json!([]));
}
