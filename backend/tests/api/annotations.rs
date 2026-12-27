use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{fake_language_model::FakeLanguageModel, test_client::TestClient};

#[sqlx::test]
async fn notes_and_highlights_are_private(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_path = format!("/api/subjects/{}", client.introduce_entropy().await);
    let subject = client.get(&subject_path).await.body;
    let inquiry_id = subject["inquiries"][0]["id"].as_str().unwrap();
    let bookmark_path = format!("/api/inquiries/{inquiry_id}/bookmarks");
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

    let passage_notes_path = format!("/api/inquiries/{inquiry_id}/notes");
    let passage = json!({ "start_position": 8, "end_position": 14, "quote": "counts" });
    let passage_note = json!({ "content": "Like counting cards", "passage": passage });
    let response = stranger
        .send(Method::POST, &passage_notes_path, passage_note.clone())
        .await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
    let response = client
        .send(Method::POST, &passage_notes_path, passage_note)
        .await;
    assert_eq!(response.status, StatusCode::CREATED);
    let notes = client.get(&notes_path).await.body;
    assert_eq!(notes[0]["passage"], json!(null));
    assert_eq!(notes[1]["passage"]["quote"], "counts");
    assert_eq!(notes[1]["passage"]["inquiry_id"], inquiry_id);

    let highlight = |start: i32, end: i32, replaced_ids: Value| {
        let passage = json!({
            "start_position": start,
            "end_position": end,
            "quote": "possible arrangements",
        });
        json!({ "passage": passage, "replaced_bookmark_ids": replaced_ids })
    };
    let response = stranger
        .send(Method::POST, &bookmark_path, highlight(0, 10, json!([])))
        .await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
    let response = client
        .send(Method::POST, &bookmark_path, highlight(10, 10, json!([])))
        .await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    for (start, end) in [(0, 10), (20, 30)] {
        let request = highlight(start, end, json!([]));
        let response = client.send(Method::POST, &bookmark_path, request).await;
        assert_eq!(response.status, StatusCode::CREATED);
    }
    let first_id = client.get("/api/bookmarks").await.body[0]["id"].clone();
    let request = highlight(5, 15, json!([first_id]));
    client.send(Method::POST, &bookmark_path, request).await;

    let bookmarks = client.get("/api/bookmarks").await.body;
    assert_eq!(bookmarks.as_array().unwrap().len(), 2);
    assert_eq!(bookmarks[0]["start_position"], 5);
    assert_eq!(bookmarks[1]["start_position"], 20);
    assert_eq!(bookmarks[0]["subject_id"], subject["id"]);
    for bookmark in bookmarks.as_array().unwrap() {
        let path = format!("/api/bookmarks/{}", bookmark["id"].as_str().unwrap());
        stranger.send(Method::DELETE, &path, json!(null)).await;
        assert_eq!(client.get("/api/bookmarks").await.body, bookmarks);
    }
    for bookmark in bookmarks.as_array().unwrap() {
        let path = format!("/api/bookmarks/{}", bookmark["id"].as_str().unwrap());
        client.send(Method::DELETE, &path, json!(null)).await;
    }
    assert_eq!(client.get("/api/bookmarks").await.body, json!([]));
}

#[sqlx::test]
async fn favorites_belong_to_the_owner_of_the_subject(database: PgPool) {
    let language_model = FakeLanguageModel::teaching_entropy().await;
    let mut client = TestClient::registered(database.clone(), "learner@example.com").await;
    client
        .connect_language_model(&language_model.base_url)
        .await;
    let subject_id = client.introduce_entropy().await;
    let path = format!("/api/subjects/{subject_id}/favorite");
    let mut stranger = TestClient::registered(database, "stranger@example.com").await;

    let refusal = stranger.send(Method::PUT, &path, json!(null)).await;
    assert_eq!(refusal.status, StatusCode::NOT_FOUND);
    assert_eq!(client.get("/api/favorites").await.body, json!([]));
    for _ in 0..2 {
        client.send(Method::PUT, &path, json!(null)).await;
    }
    stranger.send(Method::DELETE, &path, json!(null)).await;
    assert_eq!(client.get("/api/favorites").await.body, json!([subject_id]));
    assert_eq!(stranger.get("/api/favorites").await.body, json!([]));
    client.send(Method::DELETE, &path, json!(null)).await;
    assert_eq!(client.get("/api/favorites").await.body, json!([]));
}
